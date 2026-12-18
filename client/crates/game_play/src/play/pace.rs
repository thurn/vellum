//! How fast a script plays beside the timings it was sent: faster while many updates wait, or
//! with reduced motion on, by the rate a script starts with (`rate_for`), and faster step by
//! step as a long run of resolutions goes on (`quicken`, `vellum_protocol::script::Chain`).

use vellum_protocol::GameUpdate;
use vellum_protocol::script::StepTiming;

use super::Show;
use super::playing::timings_of;

impl Show {
    /// The rate a script starts with, counting itself among the `waiting` scripts.
    pub(super) fn rate_for(&self, waiting: usize) -> u64 {
        let catch_up = self.table.data().catch_up;
        if self.reduce_motion {
            return catch_up.reduced;
        }
        match waiting {
            n if self.catch_up && n > catch_up.quadruple => 4,
            n if self.catch_up && n > catch_up.double => 2,
            _ => 1,
        }
    }

    /// The timings `update`'s script plays with: `timings`, or the ones it carries, each step
    /// quickened by how far into a run of resolutions it comes. Every script given counts
    /// toward the run, in the order given, so a capture plays the same however it is drawn.
    pub(super) fn quicken(
        &mut self,
        update: &GameUpdate,
        timings: Option<Vec<StepTiming>>,
    ) -> Option<Vec<StepTiming>> {
        let Some(script) = &update.view.script else {
            return timings;
        };
        self.chain
            .quicken(script, timings_of(update, timings.as_deref()))
            .or(timings)
    }
}
