//! The agent-neutral picture of one agent session: who runs it, how it was launched, and where it
//! stands. Every harness's own vocabulary is read into these types by an adapter module.

use std::borrow::Cow;

use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The harness running a session. Open on purpose: each adapter declares its own identifier, so
/// adding a harness never changes this type.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Harness(pub Cow<'static, str>);

/// One agent session as a list would show it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Session {
    pub harness: Harness,
    /// The harness's own id for the session (lower case where the harness ignores case).
    pub native_id: String,
    /// The harness's display name for it, when it has one.
    pub name: Option<String>,
    pub launch: Launch,
    pub state: State,
}

/// What the session was started for and from. Harness records give the process and directory;
/// `group`, `prompt`, and `launch_id` come from whoever launched it, since no harness record keeps
/// them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Launch {
    pub pid: Option<u32>,
    pub cwd: Option<String>,
    pub started_at: Option<Timestamp>,
    /// The launcher's grouping (a topic, a project, a queue).
    pub group: Option<String>,
    /// The prompt it was started with.
    pub prompt: Option<String>,
    /// Opaque launcher audit/correlation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_id: Option<String>,
}

/// One observation of where a session stands, from one source.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct State {
    pub phase: Phase,
    /// When the session entered this phase, when the source says.
    pub since: Option<Timestamp>,
    /// The source's own words for it (a status message, the native status), for display only.
    pub detail: Option<String>,
    pub source: Source,
}

/// Where an observation came from; it decides ties in [`crate::merge::merge`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The harness's own record of the session.
    Harness,
    /// What the program reported to its terminal.
    Terminal,
    /// The process as its parent saw it (its exit).
    Process,
}

/// Where the session is in its work. Each variant carries exactly what that phase has: only a
/// blocked session has a request, only a failed one a failure, only an exited one an exit code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Phase {
    /// On a turn.
    Working,
    /// Stopped mid-turn until the owner answers.
    Blocked { request: Request },
    /// The turn is over and the next move is the owner's (a result may be unread).
    Waiting,
    /// Alive with nothing pending.
    Idle,
    /// Alive, but the source does not say how it stands.
    Unknown,
    /// The run ended in a failure.
    Failed { failure: Failure },
    /// The process is gone.
    Exited { code: Option<i32> },
}

/// What a blocked session asks of the owner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Request {
    pub kind: RequestKind,
    /// The harness's own words for it.
    pub detail: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RequestKind {
    /// Approve or deny an action.
    Permission,
    /// Answer a question or give input.
    Question,
    /// Sign in again.
    Auth,
    /// Accept or revise a proposed plan.
    Plan,
    Other,
}

/// Why a run failed. Producers redact credentials before building one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Failure {
    pub class: FailureClass,
    pub message: Option<String>,
    /// Whether trying again can succeed, when known.
    pub retryable: Option<bool>,
    /// When a usage limit lifts, when known.
    pub reset_at: Option<Timestamp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FailureClass {
    /// Quota, rate or spend limit of the account.
    UsageLimit,
    /// The model provider refused or failed.
    Provider,
    /// The connection to the provider failed.
    Transport,
    /// The harness was not allowed to act.
    Permission,
    Unknown,
}

impl State {
    pub fn new(phase: Phase, since: Option<Timestamp>, source: Source) -> Self {
        Self {
            phase,
            since,
            detail: None,
            source,
        }
    }

    pub fn with_detail(mut self, detail: Option<impl Into<String>>) -> Self {
        self.detail = detail.map(Into::into).filter(|d: &String| !d.is_empty());
        self
    }

    /// The process's exit as its parent observed it.
    pub fn exit(code: Option<i32>, at: Option<Timestamp>) -> Self {
        Self::new(Phase::Exited { code }, at, Source::Process)
    }
}
