//! The time limits of one request to the hub.

use std::time::Duration;

/// How long one attempt at a request may take.
#[derive(Clone, Copy)]
pub enum Patience {
    /// Ten seconds in all, or what is left of the retry budget when that is less.
    Brief,
    /// A long poll: this much, while the hub holds the request, and ten seconds more.
    Hold(Duration),
    /// A large download: as long as it needs, while no single read waits longer than this.
    Stall(Duration),
}

/// The time limits of one attempt: all of it, its connection, and each read from the hub.
pub struct Limits {
    pub whole: Option<Duration>,
    pub connect: Option<Duration>,
    pub per_read: Option<Duration>,
}

impl Patience {
    /// The limits of an attempt made with `left` of the retry `budget`.
    pub fn limits(self, budget: Duration, left: Duration) -> Limits {
        const BRIEF: Duration = Duration::from_secs(10);
        let whole = match self {
            Patience::Brief if budget.is_zero() => BRIEF,
            Patience::Brief => left.clamp(Duration::from_millis(1), BRIEF),
            Patience::Hold(hold) => hold + BRIEF,
            Patience::Stall(stall) => {
                return Limits {
                    whole: None,
                    connect: Some(BRIEF),
                    per_read: Some(stall),
                };
            }
        };
        Limits {
            whole: Some(whole),
            connect: None,
            per_read: None,
        }
    }
}
