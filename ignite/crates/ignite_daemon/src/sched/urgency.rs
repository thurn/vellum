//! Emergencies, rushes and landings' turns, the work the scheduler serves ahead of every class but a tip round's
//! build checks (docs/ignite.md, "Cores, memory and shared resources").

use serde::{Deserialize, Serialize};

use super::{GrantRequest, Limits, Scheduler};

/// Work scheduled ahead of every class, behind only a tip round's build checks: such a request
/// is ranked in `land`, goes first within it, may take every shared core, and its grant never
/// gives cores back for another request (`ledger/order.rs`). Earlier variants go first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Urgency {
    /// A command of an `incident` or `justiciar` ticket, of a ticket the emergency in force
    /// lets land, or of a repair ticket that a release train waits for. A justiciar ticket's test
    /// loses it once it has gone on for [`super::LONG_RUN_SECONDS`].
    Emergency,
    /// A command of a session the operator rushed with `/rush` (see [`crate::rush`]).
    Rush,
    /// A command of the landing that holds the `staging` lease for its turn, which every other
    /// landing waits for (see [`crate::land`]).
    Turn,
}

impl Limits {
    /// The most cores `request` may hold: every shared core for an urgent command
    /// ([`Urgency`]), which is meant to finish first, or for a nightly exploration in a cloud
    /// container, which has no other work, [`Limits::max_fixed_run`] for an `ignite run` that
    /// cannot give cores back, urgent or not, and [`Limits::max_per_command`] otherwise.
    pub fn max_for(&self, request: &GrantRequest) -> u32 {
        if request.reserve == Some(ignite_core::traits::Reserve::Audit) {
            1
        } else if request.run && !request.grows {
            self.max_fixed_run()
        } else if request.urgency.is_some()
            || request.reserve == Some(ignite_core::traits::Reserve::Container)
        {
            self.cores.max(1)
        } else {
            self.max_per_command()
        }
    }
}

impl Scheduler {
    /// Whether a rushed session's command holds a grant or waits for one, during which the
    /// machine starts no ordinary workers (see [`crate::rush`]).
    pub fn rush_busy(&self) -> bool {
        let status = self.status();
        status.rush_running + status.rush_waiting > 0
    }
}
