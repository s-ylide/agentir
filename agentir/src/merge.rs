//! Combining what several sources say of one session (its harness record, its terminal status,
//! its process exit) into the one state the session is shown in.

use crate::session::{Phase, Session, Source, State};

/// The state that speaks for a session among several observations of it:
///
/// 1. an exit wins: a gone process has no live state, whatever was recorded before;
/// 2. otherwise the newest observation wins, and one with a time beats one without;
/// 3. at equal or unknown times the harness record beats the terminal status, which beats the
///    process, because the harness record says the most (what a blocked session waits for).
pub fn merge(first: State, rest: impl IntoIterator<Item = State>) -> State {
    let rank = |s: &State| {
        (
            matches!(s.phase, Phase::Exited { .. }),
            s.since,
            match s.source {
                Source::Harness => 2u8,
                Source::Terminal => 1,
                Source::Process => 0,
            },
        )
    };
    rest.into_iter().fold(
        first,
        |best, s| if rank(&s) > rank(&best) { s } else { best },
    )
}

impl Session {
    /// The session with `more` observations merged into its own state by [`merge`].
    pub fn observe(mut self, more: impl IntoIterator<Item = State>) -> Self {
        self.state = merge(self.state, more);
        self
    }
}
