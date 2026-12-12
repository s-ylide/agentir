//! Reads Claude Code's per-process session registry, `<config dir>/sessions/<pid>.json`: the entry a
//! live interactive Claude Code keeps of itself (`sessionId`, `name`, `status`, `waitingFor`,
//! `statusUpdatedAt` in epoch ms, `pid`, `cwd`, `startedAt`).

use std::borrow::Cow;

use jiff::Timestamp;
use serde_json::Value;

use crate::session::{Harness, Launch, Phase, Request, RequestKind, Session, Source, State};
use crate::text;

pub const HARNESS: Harness = Harness(Cow::Borrowed("claude-code"));

/// The session one registry entry describes; `None` when the entry has no session id.
pub fn session(entry: &Value) -> Option<Session> {
    let native_id = text(entry, "sessionId")?.to_lowercase();
    let waiting_for = text(entry, "waitingFor");
    let status = text(entry, "status");
    let phase = match status.as_deref() {
        Some("busy") => Phase::Working,
        Some("waiting") => Phase::Blocked {
            request: Request {
                kind: request_kind(waiting_for.as_deref()),
                detail: waiting_for.clone(),
            },
        },
        // At its prompt with the turn over: the next move is the owner's.
        Some("idle") => Phase::Waiting,
        Some("shell") => Phase::Idle,
        _ => Phase::Unknown,
    };
    Some(Session {
        harness: HARNESS,
        native_id,
        name: text(entry, "name"),
        launch: Launch {
            pid: entry["pid"].as_u64().and_then(|p| u32::try_from(p).ok()),
            cwd: text(entry, "cwd"),
            started_at: millis(entry, "startedAt"),
            group: None,
            prompt: None,
            launch_id: None,
        },
        state: State::new(phase, millis(entry, "statusUpdatedAt"), Source::Harness)
            .with_detail(waiting_for.or(status)),
    })
}

fn request_kind(waiting_for: Option<&str>) -> RequestKind {
    match waiting_for {
        Some("permission prompt" | "sandbox request" | "worker request") => RequestKind::Permission,
        Some("input needed") => RequestKind::Question,
        Some("goal proposal") => RequestKind::Plan,
        _ => RequestKind::Other,
    }
}

fn millis(entry: &Value, key: &str) -> Option<Timestamp> {
    Timestamp::from_millisecond(entry[key].as_i64()?).ok()
}
