//! A session as its harness's own port tells it: where it stands, and what only somebody connected
//! to the harness can know (the running turn, what it asks and how it may be answered, the work
//! left running behind it, the draft in its prompt box, when its prompt cache runs out).

use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::session::{RequestKind, Session};

/// One session read through its harness's port.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Live {
    pub session: Session,
    /// The main conversation's running turn.
    pub turn: Option<Turn>,
    /// What it asks the owner now, each answerable from outside by its id.
    pub asks: Vec<Ask>,
    /// What goes on without a turn: a session at its prompt with something in here is not done.
    pub background: Vec<Background>,
    /// `None` where the harness draws no prompt box.
    pub draft: Option<Draft>,
    /// `None` before the first response.
    pub cache: Option<PromptCache>,
    pub model: Model,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Turn {
    /// The harness's own id for it: what an interruption or a steer names, so that neither reaches
    /// a later turn.
    pub id: String,
    pub since: Option<Timestamp>,
}

/// A question the session is stopped on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Ask {
    pub id: String,
    pub kind: RequestKind,
    /// The tool that wants to run, for a permission.
    pub tool: Option<String>,
    /// What it wants to do, in the harness's words (a command line, a path, a plan).
    pub detail: Option<String>,
    /// What to choose between, for a question.
    pub questions: Vec<Question>,
    /// What an approval can allow from now on, each named by its place in this list.
    pub lasting: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Question {
    pub text: String,
    pub header: Option<String>,
    pub choices: Vec<Choice>,
    /// Several choices may be taken together.
    pub many: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Choice {
    pub label: String,
    pub description: Option<String>,
}

/// Work the session started that goes on whether or not a turn runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Background {
    pub id: String,
    pub kind: BackgroundKind,
    /// What it is for, in the words it was started with.
    pub label: String,
    /// The command line of a shell.
    pub command: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundKind {
    Shell,
    Agent,
    /// Watches something and wakes the session on it.
    Monitor,
    Workflow,
    Other,
}

/// What stands in the prompt box, typed and not sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Draft {
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PromptCache {
    /// When it runs out unless a request reads it first; `None` when nothing is cached.
    pub expires_at: Option<Timestamp>,
    /// How long it lives after a request.
    pub ttl_seconds: u32,
    /// What the next request writes again once it ran out, when known.
    pub recache_tokens: Option<u64>,
}

/// What answers the next request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Model {
    pub id: String,
    pub effort: Option<String>,
}
