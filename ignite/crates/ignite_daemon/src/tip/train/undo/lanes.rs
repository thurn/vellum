//! The culprit search of a failed train, one check family at a time in each of one or two lanes.
//!
//! Release train 34 failed 14 checks of one family and 7 of another at 9:00 PM on December 23.
//! Its search probed four commits for the first family and none for the second before the
//! 30-minute repair window ended. A machine with more than two landing trees now searches two
//! families at once. The second lane never takes the last free landing tree, so a landing's
//! replay can still run.
//!
//! Both lanes stop before anything is reverted, because a revert moves the head they search for.

use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use ignite_core::ids::Commit;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Record, Response};
use ignite_core::traits::{Error, Result};

use super::super::Claim;
use super::super::watch::unless_ended;
use super::attribute::Confirmed;
use crate::server::Context;
use crate::steps;
use crate::tip::batch::{Lane, Watch};
use crate::tip::{TipCheck, TipLanding, TipVerifier};

/// Whether the train's repair window has ended.
pub(super) fn window_over(ctx: &Context, record: &Record) -> bool {
    record.defer_at.is_some_and(|at| ctx.clock.now() >= at)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The families of a train's failures still to search, and the culprits confirmed so far.
pub(super) struct FamilySearch<'a> {
    ctx: &'a Context,
    lease: &'a Claim,
    response: &'a Response,
    record: &'a Record,
    groups: &'a [TipLanding],
    cut: &'a Commit,
    /// Whether the search began after the repair window ended.
    late: bool,
    limit: Timestamp,
    queue: Mutex<VecDeque<Vec<&'a TipCheck>>>,
    confirmed: Mutex<Vec<Confirmed<'a>>>,
    /// Raised to stop both lanes: one has a culprit to revert now, or could not go on.
    halt: AtomicBool,
    failed: Mutex<Option<Error>>,
}

impl<'a> FamilySearch<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        ctx: &'a Context,
        lease: &'a Claim,
        response: &'a Response,
        record: &'a Record,
        groups: &'a [TipLanding],
        late: bool,
        limit: Timestamp,
        families: Vec<Vec<&'a TipCheck>>,
    ) -> Self {
        Self {
            ctx,
            lease,
            response,
            record,
            groups,
            cut: groups
                .last()
                .and_then(TipLanding::last)
                .expect("checked cut"),
            late,
            limit,
            queue: Mutex::new(families.into()),
            confirmed: Mutex::default(),
            halt: AtomicBool::new(false),
            failed: Mutex::default(),
        }
    }

    /// Whether the end of the repair window ends this search. A broken build is reverted
    /// whatever the window says.
    fn ended(&self) -> bool {
        !self.late && self.record.broken_build.is_none() && window_over(self.ctx, self.record)
    }

    /// Whether a family is left to search and there is time for it.
    pub(super) fn goes_on(&self) -> bool {
        !lock(&self.queue).is_empty() && self.ctx.clock.now() < self.limit && !self.ended()
    }

    /// Whether `culprit` is reverted now, rather than when the repair window ends.
    fn is_ready(&self, culprit: &Confirmed<'_>) -> bool {
        window_over(self.ctx, self.record)
            || self.record.broken_build.as_ref() == Some(&culprit.check.key)
    }

    /// Takes the confirmed culprits to revert now.
    pub(super) fn take_ready(&self) -> Vec<Confirmed<'a>> {
        let mut confirmed = lock(&self.confirmed);
        let (ready, waiting) = std::mem::take(&mut *confirmed)
            .into_iter()
            .partition(|culprit| self.is_ready(culprit));
        *confirmed = waiting;
        ready
    }

    /// Searches the queued families until none is left, the window ends or a culprit is to be
    /// reverted now. When this returns, no probe runs.
    pub(super) fn run(&mut self, verifier: &mut TipVerifier, failures: &[ResultKey]) -> Result<()> {
        *self.halt.get_mut() = false;
        let search = &*self;
        let (ctx, pin) = (search.ctx, &search.record.pin);
        let two = verifier.work.parallel() > 1 && lock(&search.queue).len() > 1;
        let lanes = |verifier: &TipVerifier| {
            // The second lane works for the round's activity, so a stop reaches its probes too.
            let activity = steps::current();
            thread::scope(|scope| {
                if two {
                    scope.spawn(move || {
                        let _entered = activity.as_ref().map(steps::Activity::enter);
                        search.drain(verifier, Lane::Beside);
                    });
                }
                search.drain(verifier, Lane::First);
            });
            Ok(())
        };
        // A culprit reaches `confirmed` as soon as the hub has recorded it, so a cancelled
        // search loses only the ranges it was still narrowing.
        let searched = unless_ended(
            &format!("train {}'s culprit search", pin.train.0),
            |_| {
                if search.ended() {
                    Some(((), "the repair window ended"))
                } else if search.halt.load(Ordering::SeqCst) {
                    Some(((), "the other family's search ended it"))
                } else {
                    None
                }
            },
            || verifier.during_search(ctx, &pin.head, failures.to_vec(), search.limit, lanes),
        );
        if let Some(error) = lock(&search.failed).take() {
            return Err(error);
        }
        searched.unwrap_or(Ok(()))
    }

    fn drain(&self, verifier: &TipVerifier, lane: Lane) {
        while let Some(family) = self.next() {
            self.search(verifier, lane, family);
            if lock(&self.confirmed).iter().any(|c| self.is_ready(c)) {
                self.halt.store(true, Ordering::SeqCst);
            }
        }
    }

    fn next(&self) -> Option<Vec<&'a TipCheck>> {
        if self.halt.load(Ordering::SeqCst) || steps::stop_requested() || !self.goes_on() {
            return None;
        }
        lock(&self.queue).pop_front()
    }

    /// Searches `family`, and queues it again when the search was stopped before it confirmed a
    /// culprit, for the case that what stopped it cannot be reverted.
    fn search(&self, verifier: &TipVerifier, lane: Lane, family: Vec<&'a TipCheck>) {
        let (ctx, pin) = (self.ctx, &self.record.pin);
        let (stopped, found_any) = (Cell::new(false), Cell::new(false));
        let watch = Watch {
            lane,
            found: &mut |found| {
                let new = verifier.report_culprits(
                    ctx,
                    lane,
                    self.lease,
                    self.response,
                    pin,
                    &family,
                    found,
                )?;
                found_any.set(found_any.get() || !new.is_empty());
                lock(&self.confirmed).extend(new);
                Ok(())
            },
            stop: &|| {
                let stop = self.halt.load(Ordering::SeqCst)
                    || self.ended()
                    || (window_over(ctx, self.record) && !lock(&self.confirmed).is_empty());
                stopped.set(stopped.get() || stop);
                stop
            },
        };
        let good = &self.record.expected_master;
        let result = verifier.watch_bisection(ctx, good, self.cut, &family, self.groups, watch);
        // Whoever stopped the round answers for the error that the stop causes here.
        let cancelled = steps::stop_requested();
        match result {
            Err(error) if !cancelled => {
                lock(&self.failed).get_or_insert(error);
                self.halt.store(true, Ordering::SeqCst);
            }
            _ if (cancelled || stopped.get()) && !found_any.get() => {
                lock(&self.queue).push_front(family);
            }
            _ => {}
        }
    }
}
