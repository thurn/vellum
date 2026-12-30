//! A verb process's command waits for cores without the build outputs its process has locked.
//!
//! The daemon has the queue for cores and the verb process has the locks, so the two take turns.
//! While the command is queued, the daemon answers `host-run` with [`RunReply::Lend`]. When its
//! cores come, the answer is [`RunReply::Granted`], and the command starts only once the process
//! says that it has the outputs back. If another command uses them by then, the cores go back.

use std::sync::PoisonError;
use std::time::Duration;

use ignite_core::protocol::host::{Outputs, RunReply};
use ignite_core::traits::Yields;

use super::Pending;
use crate::handles::lock;

/// How often a wait for the verb process looks whether its command is still wanted.
const CANCEL_POLL: Duration = Duration::from_millis(250);

/// The outputs of one `host-run` call, for the thread that queues its command.
pub(super) struct Handoff<'a> {
    pub pending: &'a Pending<RunReply>,
    pub cancelled: &'a dyn Fn() -> bool,
    /// What the command waits for, such as `8 cores`.
    pub what: String,
}

impl Yields for Handoff<'_> {
    fn give_up(&self) {
        let what = self.what.clone();
        self.pending.notify(RunReply::Lend { what });
    }

    fn take_back(&self) -> bool {
        self.pending.notify(RunReply::Granted);
        let mut state = lock(&self.pending.state);
        while state.notice.is_some() {
            drop(state);
            if (self.cancelled)() {
                return false;
            }
            state = lock(&self.pending.state);
            if state.notice.is_some() {
                (state, _) = self
                    .pending
                    .changed
                    .wait_timeout(state, CANCEL_POLL)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        }
        !state.withdrawn
    }

    /// The verb process waits for the outputs itself, and its next call queues the command again.
    fn wait_for_turn(&self) -> bool {
        false
    }
}

impl Pending<RunReply> {
    fn notify(&self, notice: RunReply) {
        lock(&self.state).notice = Some(notice);
        self.changed.notify_all();
    }

    /// Takes what the verb process says of its outputs. A notice stays until the process has
    /// done what it asks, because the connection that carried it may have been cut.
    pub(super) fn answer(&self, outputs: Outputs) {
        let mut state = lock(&self.state);
        state.withdrawn |= outputs == Outputs::Busy;
        let done = match state.notice {
            Some(RunReply::Lend { .. }) => outputs == Outputs::Lent,
            Some(RunReply::Granted) => outputs != Outputs::Lent,
            _ => false,
        };
        if done {
            state.notice = None;
            drop(state);
            self.changed.notify_all();
        }
    }
}
