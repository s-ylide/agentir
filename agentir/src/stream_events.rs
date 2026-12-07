//! Reads the stream-json events of a headless Antigravity (agy) run: `init`, `step_update` and the
//! closing `result` (`status` SUCCESS, CANCELED, INTERRUPTED, INVALID or ERROR, with `error`).

use std::borrow::Cow;

use serde_json::Value;

use crate::session::{Failure, FailureClass, Harness, Phase, Source, State};
use crate::text;

pub const HARNESS: Harness = Harness(Cow::Borrowed("antigravity"));

/// The state one event shows; `None` for events that say nothing of it.
pub fn observe(event: &Value) -> Option<State> {
    let phase = match event["event"].as_str()? {
        "init" | "step_update" => Phase::Working,
        "result" => return Some(result(&event["result"])),
        _ => return None,
    };
    Some(State::new(phase, None, Source::Harness))
}

/// The run's conversation id, which any of its events may carry.
pub fn conversation(event: &Value) -> Option<String> {
    let body = &event[event["event"].as_str()?];
    text(body, "conversation_id")
}

/// The run ended without a `result` event: only its stderr tells why.
pub fn exited_without_result(stderr: &str) -> State {
    let class = if is_usage_limit(stderr) {
        FailureClass::UsageLimit
    } else {
        FailureClass::Unknown
    };
    let message = stderr.lines().rev().find(|l| !l.trim().is_empty());
    failed(class, message.map(str::trim).map(String::from))
}

fn result(r: &Value) -> State {
    let status = text(r, "status").unwrap_or_default();
    let error = match &r["error"] {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        e => Some(text(e, "message").unwrap_or_else(|| e.to_string())),
    };
    if error.as_deref().is_some_and(is_usage_limit) {
        return failed(FailureClass::UsageLimit, error);
    }
    let phase = match status.as_str() {
        // The turn ended, finished or stopped: either way the next move is the owner's.
        "SUCCESS" | "CANCELED" | "CANCELLED" | "INTERRUPTED" => Phase::Waiting,
        "ERROR" => return failed(FailureClass::Provider, error),
        _ => return failed(FailureClass::Unknown, error.or(Some(status))),
    };
    State::new(phase, None, Source::Harness).with_detail(Some(status))
}

fn failed(class: FailureClass, message: Option<String>) -> State {
    let failure = Failure {
        class,
        message,
        retryable: (class == FailureClass::UsageLimit).then_some(true),
        reset_at: None,
    };
    State::new(Phase::Failed { failure }, None, Source::Harness)
}

/// Whether an error says the account's quota or rate limit ran out.
fn is_usage_limit(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    [
        "quota",
        "resource_exhausted",
        "resource exhausted",
        "out of credits",
        "spend cap",
        "rate limit",
        "too many requests",
        " 429",
    ]
    .iter()
    .any(|k| t.contains(k))
}
