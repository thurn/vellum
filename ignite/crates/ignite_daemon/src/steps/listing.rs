//! The families an activity lists at once, and which of them its step names.
//!
//! A round lists several families on threads of their own. Each used to replace the activity's
//! one step and to put back the step before it, which could be a family that had ended. On
//! December 28, 2026 `ignite status` named `client-interface` for most of the 37 minutes that a
//! round waited for `script`. The step now names the listing that has run longest.

use super::{Activity, Arc, State, StepAt, current, lock};

/// Shows that `family` is being listed in `tree` until the guard is dropped.
#[must_use = "the listing ends when the guard is dropped"]
pub(crate) fn listing(family: &str, tree: &str) -> UnderWay {
    UnderWay {
        held: current().map(|activity| {
            let text = format!("listing family {family} in {tree}");
            let mut state = lock(&activity.state);
            activity.sample_disk(&mut state);
            activity.record_gate_stage(&text);
            let now = activity.clock.now();
            state.charge_waits(now);
            state.observers.retain(|o| o.send(text.clone()).is_ok());
            let id = state.next_wait;
            state.next_wait += 1;
            state.listings.push((id, (text, now)));
            drop(state);
            (activity, id)
        }),
    }
}

/// The guard [`listing`] returns.
pub(crate) struct UnderWay {
    held: Option<(Arc<Activity>, u64)>,
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        if let Some((activity, id)) = self.held.take() {
            let mut state = lock(&activity.state);
            state.charge_waits(activity.clock.now());
            state.listings.retain(|(listing, _)| *listing != id);
            if !std::thread::panicking()
                && let Some((text, _)) = state.shown_step()
            {
                activity.record_gate_stage(text);
            }
        }
    }
}

impl State {
    /// The step to show: the listing that began first of those under way, or else the last step
    /// recorded.
    pub(super) fn shown_step(&self) -> Option<&StepAt> {
        let oldest = self.listings.first().map(|(_, step)| step);
        oldest.or(self.step.as_ref())
    }
}
