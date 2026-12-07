//! What a list of sessions should show for each and how urgently: the one derived reading every
//! consumer shares, so no two lists rank the same session differently.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::session::{Phase, Session};

/// How much a session wants the owner, most urgent first: the declaration order is the sort order.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Attention {
    /// Blocked on the owner: nothing moves until they answer.
    NeedsOwner,
    /// Its run failed: nothing moves until the owner resumes or retries it.
    Failed,
    /// Busy; nothing to do but watch.
    Working,
    /// Its turn is over; the next prompt is the owner's to give.
    OwnerTurn,
    /// Alive with nothing new.
    Idle,
    /// Its process is gone.
    Exited,
}

impl From<&Phase> for Attention {
    fn from(phase: &Phase) -> Self {
        match phase {
            Phase::Blocked { .. } => Self::NeedsOwner,
            Phase::Working => Self::Working,
            Phase::Waiting => Self::OwnerTurn,
            Phase::Idle | Phase::Unknown => Self::Idle,
            Phase::Failed { .. } => Self::Failed,
            Phase::Exited { .. } => Self::Exited,
        }
    }
}

/// A session with its attention, as listed for a consumer that should not derive it again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Entry {
    pub attention: Attention,
    #[serde(flatten)]
    pub session: Session,
}

impl From<Session> for Entry {
    fn from(session: Session) -> Self {
        Self {
            attention: Attention::from(&session.state.phase),
            session,
        }
    }
}
