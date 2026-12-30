//! agentir: one agent-neutral reading of where an agent session stands, whatever harness runs it.
//! [`session`] holds the types, [`live`] what a harness's own port adds to them, [`attention`] what a
//! list shows, [`merge`] how sources combine; each other module reads one native source into those types, as pure functions over values
//! already read.

pub mod attention;
pub mod live;
pub mod merge;
pub mod program_status;
pub mod session;
pub mod session_registry;
pub mod stream_events;

use serde_json::Value;

/// A non-empty, trimmed string field of a JSON object.
pub(crate) fn text(object: &Value, key: &str) -> Option<String> {
    object[key]
        .as_str()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(String::from)
}
