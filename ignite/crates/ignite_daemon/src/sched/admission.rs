//! Publishes the scheduler's decision while a command waits for a grant.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use ignite_core::protocol::Class;

use super::ledger::Blocker;
use super::{CANCEL_RECHECK, Grant, GrantRequest, Scheduler};
use crate::steps::Activity;

/// One queued request. The scheduler owns it until the request is granted or withdrawn.
pub(crate) struct Admission {
    target: String,
    listing: Option<String>,
    blocker: Mutex<Option<Blocker>>,
    wait: Mutex<Option<(Weak<Activity>, u64)>>,
}

impl Admission {
    fn wait_text(&self, blocker: Option<&Blocker>) -> (String, Option<String>) {
        if let Some(name) = blocker.and_then(Blocker::resource) {
            return (crate::steps::waited::resource_wait(name), None);
        }
        let reason = blocker.map(|blocker| {
            if let (Blocker::OwnLint, Some(family)) = (blocker, &self.listing) {
                format!("{family}: {blocker}")
            } else {
                blocker.to_string()
            }
        });
        (self.target.clone(), reason)
    }

    pub(super) fn blocked_by(&self, blocker: Blocker) {
        let (what, reason) = self.wait_text(Some(&blocker));
        *self.blocker.lock().unwrap_or_else(PoisonError::into_inner) = Some(blocker);
        let target = self
            .wait
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .and_then(|(activity, id)| Some((activity.upgrade()?, *id)));
        if let Some((activity, id)) = target {
            activity.update_wait_with_reason(id, &what, None, None, reason);
        }
    }

    /// Keep the displayed target stable as the pool changes. Resource waits already have
    /// their own cause. For core waits, save the scheduler's decision with the elapsed time.
    fn record_wait(&self, waiting: &mut Option<crate::steps::Waiting>) {
        let blocker = self
            .blocker
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let (what, reason) = self.wait_text(blocker.as_ref());
        let created = waiting.is_none();
        let wait = waiting.get_or_insert_with(|| {
            crate::steps::waited::waiting_for_cores_with_reason(&what, reason.clone())
        });
        if let Some((activity, id)) = wait.wait_target() {
            *self.wait.lock().unwrap_or_else(PoisonError::into_inner) =
                Some((Arc::downgrade(&activity), id));
        }
        if !created {
            wait.update_with_reason(&what, None, None, reason);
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

    /// The time by which requests are placed in the queue.
    pub(crate) fn now(&self) -> ignite_core::time::Timestamp {
        self.clock.now()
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
        let listing = request
            .beside
            .as_ref()
            .filter(|beside| !beside.lint)
            .and_then(|_| crate::steps::waited::listing_on_thread());
        let mut target = Self::describe(request.class, request.cores);
        if let Some(family) = &listing {
            use std::fmt::Write as _;
            let _ = write!(target, " to list {family}");
        }
        let mut state = self.lock();
        let id = state.ledger.enqueue(request.clone(), since);
        let admission = Arc::new(Admission {
            target,
            listing,
            blocker: Mutex::new(None),
            wait: Mutex::new(None),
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
            admission.record_wait(&mut waiting);
            state = self
                .changed
                .wait_timeout(state, CANCEL_RECHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use ignite_core::fakes::FakeClock;
    use ignite_core::time::Timestamp;

    use super::{Admission, Blocker};
    use crate::steps::{Kind, Steps, Work};

    #[test]
    fn a_core_wait_records_each_blocker_without_restarting_the_wait() {
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let steps = Steps::new(clock.clone());
        let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
        let _entered = land.enter();
        let _listing = crate::steps::waiting("listing check families");
        let _family = crate::steps::listing_family("unit").unwrap();
        let admission = Admission {
            target: "1 cores for land work (target) to list unit".to_owned(),
            listing: crate::steps::waited::listing_on_thread(),
            blocker: Mutex::new(None),
            wait: Mutex::new(None),
        };
        let mut waiting = None;
        for (blocker, seconds) in [
            (Blocker::Reclaiming, 3.0),
            (
                Blocker::SharedCores {
                    total: 4,
                    committed: 4,
                    outside: 0,
                },
                27.0,
            ),
            (Blocker::Reclaiming, 2.0),
            (Blocker::OwnLint, 3.0),
        ] {
            admission.blocked_by(blocker);
            admission.record_wait(&mut waiting);
            clock.advance(seconds);
        }
        assert_eq!(
            land.view().waiting_for.as_deref(),
            Some(admission.target.as_str())
        );
        drop(waiting);
        let finished = land.test_snapshot();
        assert_eq!(finished.by, [("cores".into(), 35.0)]);
        assert_eq!(
            finished.details["cores"],
            "27 s: shared core pool exhausted (4 of 4 cores counted for Ignite grants, 0 for outside load); 5 s: lower-priority grants returning cores; 3 s: unit: the landing's lint checks and listing share one command's cores"
        );
    }
}
