//! Progress inside one long round of a loop.
//!
//! A loop is stuck when it has neither finished a round nor made progress in one for its limit
//! (see `crate::loop_health`). Most loops only finish rounds. The tip loop waits on a round in a
//! process of its own, and a sweep of every check at a new `master` takes hours while its
//! commands finish one after another, so that loop records the round's progress here.

use super::{Activity, current, lock};

impl Activity {
    /// Records that the work got further just now.
    pub fn note_progress(&self) {
        let now = self.clock.now();
        lock(&self.state).progressed_at = Some(now);
    }
}

/// Records that the calling thread's work got further just now. Does nothing on a thread with
/// no activity.
pub fn progressed() {
    if let Some(activity) = current() {
        activity.note_progress();
    }
}
