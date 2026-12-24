//! Publishes the scheduler's decision while a command waits for a grant.

use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::protocol::Class;

use super::ledger::Blocker;
use super::{CANCEL_RECHECK, Grant, GrantRequest, Scheduler};

/// One queued request. The scheduler owns it until the request is granted or withdrawn.
pub(crate) struct Admission {
    target: String,
    blocker: Mutex<Option<Blocker>>,
}

impl Admission {
    pub(super) fn blocked_by(&self, blocker: Blocker) {
        *self.blocker.lock().unwrap_or_else(PoisonError::into_inner) = Some(blocker);
    }

    /// What the request waits for now: the shared resource that is taken, or else its cores.
    fn waits_for(&self) -> String {
        let blocker = self.blocker.lock().unwrap_or_else(PoisonError::into_inner);
        match blocker.as_ref().and_then(Blocker::resource) {
            Some(name) => crate::steps::waited::resource_wait(name),
            None => self.target.clone(),
        }
    }

    pub(crate) fn describe(&self) -> Option<String> {
        let blocker = self.blocker.lock().unwrap_or_else(PoisonError::into_inner);
        Some(format!(
            "Subprocess has not started. {} blocked by {}",
            self.target,
            blocker.as_ref()?
        ))
    }
}

impl Scheduler {
    /// What a caller can show before its request reaches the scheduler. The actual blocker is
    /// recorded once the ledger decides whether to admit the command.
    pub fn describe(class: Class, cores: u32) -> String {
        format!(
            "{} cores for {} work (target)",
            cores.max(1),
            class.as_str()
        )
    }

    /// Blocks until the request can be granted.
    pub fn acquire(&self, request: &GrantRequest) -> Grant {
        self.acquire_until(request, &|| false)
            .expect("a request that is never cancelled is granted")
    }

    /// Blocks until the request can be granted, or until `cancelled` returns true, which is
    /// asked about once every [`CANCEL_RECHECK`]; a cancelled request is withdrawn and gets
    /// `None`. While it waits, the calling thread's step (see [`crate::steps`]) says what for.
    pub fn acquire_until(
        &self,
        request: &GrantRequest,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<Grant> {
        self.acquire_since(request, self.clock.now(), cancelled)
    }

    /// [`Self::acquire_until`] for a request first asked for at `since`, which places it in the
    /// queue (see [`Ledger::enqueue`]) and counts toward its queued time. A verb process that
    /// asks again for a command after the daemon restarted passes the moment it first asked, so
    /// it keeps its place.
    pub fn acquire_since(
        &self,
        request: &GrantRequest,
        since: ignite_core::time::Timestamp,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<Grant> {
        let mut state = self.lock();
        let id = state.ledger.enqueue(request.clone(), since);
        let admission = Arc::new(Admission {
            target: Self::describe(request.class, request.cores),
            blocker: Mutex::new(None),
        });
        if let Some(activity) = crate::steps::current() {
            activity.track_admission(&admission);
            state.admission.insert(id, admission.clone());
        }
        self.advance(&mut state);
        let mut waiting: Option<crate::steps::Waiting> = None;
        loop {
            if let Some(grant) = state.ready.remove(&id) {
                return Some(grant);
            }
            if cancelled() {
                state.ledger.release(id);
                state.admission.remove(&id);
                self.advance(&mut state);
                return None;
            }
            let what = admission.waits_for();
            match &waiting {
                Some(waiting) => waiting.update(&what, None, None),
                None => waiting = Some(crate::steps::waiting_for_cores(what)),
            }
            state = self
                .changed
                .wait_timeout(state, CANCEL_RECHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}
