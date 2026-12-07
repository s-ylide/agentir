//! Reads the terminal-level Program Status protocol (OSC 7501): a record a program reports of its
//! own state to its terminal, as a terminal hands it over in JSON (`state`, `kind`, `msg`,
//! `updated_at`, `effective_app` or `app`).

use jiff::Timestamp;
use serde_json::Value;

use crate::session::{Failure, FailureClass, Phase, Request, RequestKind, Source, State};
use crate::text;

/// The state one record reports; `None` for a record without a known state (the protocol drops
/// those, and `clear` is not a state).
pub fn observe(record: &Value) -> Option<State> {
    let msg = text(record, "msg");
    let phase = match record["state"].as_str()? {
        "working" => Phase::Working,
        "done" => Phase::Waiting,
        "idle" => Phase::Idle,
        "blocked" => Phase::Blocked {
            request: Request {
                kind: match record["kind"].as_str() {
                    Some("permission") => RequestKind::Permission,
                    Some("question") => RequestKind::Question,
                    Some("auth") => RequestKind::Auth,
                    _ => RequestKind::Other,
                },
                detail: msg.clone(),
            },
        },
        "error" => Phase::Failed {
            failure: Failure {
                class: FailureClass::Unknown,
                message: msg.clone(),
                retryable: None,
                reset_at: None,
            },
        },
        _ => return None,
    };
    let since = record["updated_at"]
        .as_str()
        .and_then(|t| t.parse::<Timestamp>().ok());
    Some(State::new(phase, since, Source::Terminal).with_detail(msg))
}

/// The program that reported the record, so a caller can match it to a harness.
pub fn app(record: &Value) -> Option<String> {
    text(record, "effective_app").or_else(|| text(record, "app"))
}
