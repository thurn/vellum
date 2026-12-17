//! Whether a landing's gate runs: [`Activity::enter_gate`] and [`Activity::in_gate`].
//!
//! A daemon that restarts into a release that changed the landing code stops each landing that
//! still runs under the old build and runs it again under the new one (see
//! `server/outdated.rs`). Stopping a landing in the middle of its gate ends the commands it runs,
//! and the run again starts them over: the checks that finished come back from the result cache,
//! but a build or test batch cut off halfway is paid for twice. In the week to 2026-12-17 the 51
//! releases that changed the landing code met running landings about 40 times on the three fleet
//! machines, and one landing gated from 7:04 AM to 11:13 AM Pacific across six such restarts.
//!
//! So a landing marks the time its gate runs, the verb process reports the mark with each step
//! (`host-step`'s `gate`), and the restarted daemon asks a landing to stop only once its gate has
//! ended. The run again then finds every check of the gate in the result cache.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use super::Activity;

/// The gate's mark on an activity.
#[derive(Debug, Default)]
pub(super) struct GateState {
    /// How many [`Gate`] guards are held in this process.
    depth: AtomicU32,
    /// What the verb process last reported, for the daemon's mirror of its activity.
    reported: AtomicBool,
}

/// Held while a landing's gate runs; dropping it ends the mark.
pub struct Gate {
    activity: Arc<Activity>,
}

impl Drop for Gate {
    fn drop(&mut self) {
        self.activity.gate.depth.fetch_sub(1, Ordering::SeqCst);
        self.activity.changed.notify_all();
    }
}

impl Activity {
    /// Marks the gate as running until the guard is dropped.
    pub fn enter_gate(self: &Arc<Self>) -> Gate {
        self.gate.depth.fetch_add(1, Ordering::SeqCst);
        Gate {
            activity: self.clone(),
        }
    }

    /// Whether the work's gate runs, here or, for a verb process's activity in the daemon, as
    /// the process last reported.
    pub fn in_gate(&self) -> bool {
        self.gate.depth.load(Ordering::SeqCst) > 0 || self.gate.reported.load(Ordering::SeqCst)
    }

    /// Records what a verb process reported about its gate.
    pub(crate) fn report_gate(&self, gate: bool) {
        self.gate.reported.store(gate, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kind, Steps, Work};
    use std::sync::Arc;

    #[test]
    fn the_gate_mark_lasts_while_a_guard_is_held_or_the_process_reports_it() {
        let steps = Steps::new(Arc::new(ignite_core::time::SystemClock));
        let activity = steps.begin(Kind::Verb("land".to_owned()), Work::default());
        assert!(!activity.in_gate());
        let outer = activity.enter_gate();
        let inner = activity.enter_gate();
        drop(inner);
        assert!(activity.in_gate());
        drop(outer);
        assert!(!activity.in_gate());
        activity.report_gate(true);
        assert!(activity.in_gate());
        activity.report_gate(false);
        assert!(!activity.in_gate());
    }
}
