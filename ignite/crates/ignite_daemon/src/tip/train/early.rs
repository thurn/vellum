//! The culprit search a helper runs while the train still verifies.
//!
//! The hub learns of a failure as soon as its batch ends, but only the canonical host searches
//! for the landing that caused it, and only once its whole round is over. Release train 31's
//! first check failed at 1:22 AM on December 23, and its search could not start until 3:19 AM.
//!
//! So a machine that takes a train's portable batches (see [`super::portable`]) searches for the
//! culprits of the failures reported so far whenever no batch is free. It reports no culprit: its
//! listings and results are stored at the hub like any others, and the canonical host's own
//! search, which visits the same commits, reads them there instead of building each commit again
//! (see [`TipVerifier::stored_verdicts`]). That search still confirms each culprit with fresh
//! runs of its own, so no landing is reverted on a helper's word.
//!
//! The search gives way before its next probe when a batch is free, when the train moves to
//! another generation, or when the train needs this machine as a canonical host.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::PoisonError;

use serde::{Deserialize, Serialize};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{Action, Phase, Pin, Record, Response};
use ignite_core::traits::Result;

use super::super::batch::{Lane, Watch};
use super::super::{TipCheck, TipVerifier};
use super::after::runs_on;
use super::lease::train_moved;
use super::portable::take;
use super::send;
use super::undo::{TRAIN_SEARCH_SECONDS, search_order};
use crate::server::Context;

/// The failures of one generation this machine has already searched, saved so that neither the
/// next round nor a restart searches them again.
#[derive(Clone, Serialize, Deserialize)]
pub(in crate::tip) struct Searched {
    pin: Pin,
    failures: Vec<ResultKey>,
}

/// A verifying train with failures this machine can search and has not.
pub(super) struct Unsearched {
    pub record: Record,
    response: Response,
    failures: Vec<ResultKey>,
}

/// Why a search ended before it was done.
#[derive(Clone, Copy, PartialEq, Eq)]
enum GaveWay {
    /// The hub has leased this machine a portable batch.
    Batch,
    /// The train moved, or needs this machine for something else.
    Train,
}

impl TipVerifier {
    /// The active train when it is verifying and has failures this machine can search and has
    /// not. `None` too when the hub cannot say.
    pub(super) fn unsearched(&self, ctx: &Context) -> Option<Unsearched> {
        let (_, response) = send(ctx, Action::Show)
            .inspect_err(|error| eprintln!("ignite: cannot ask the hub about the train: {error}"))
            .ok()?;
        let record = response.status.active.clone()?;
        // An older hub names no groups.
        if record.phase != Phase::Verifying || response.groups.is_empty() {
            return None;
        }
        let local = self.local_platform(ctx);
        let done = self.searched.as_ref().filter(|s| s.pin == record.pin);
        let failures: Vec<_> = response
            .evidence_counts
            .iter()
            .filter(|counts| counts.pin == record.pin)
            .flat_map(|counts| &counts.failed)
            .filter(|key| key.platform.is_none() || key.platform == local)
            .filter(|key| runs_on(ctx, &self.host, key.check.family()))
            .filter(|key| done.is_none_or(|s| !s.failures.contains(key)))
            .cloned()
            .collect();
        (!failures.is_empty()).then_some(Unsearched {
            record,
            response,
            failures,
        })
    }

    /// Searches the failures reported so far at `pin`. Returns whether the caller should ask the
    /// hub for a batch again: `false` when there was nothing to search or the train no longer
    /// wants this round.
    pub(super) fn search_early(&mut self, ctx: &Context, pin: &Pin) -> Result<bool> {
        let Some(Unsearched {
            record,
            response,
            failures,
        }) = self
            .unsearched(ctx)
            .filter(|found| found.record.pin == *pin)
        else {
            return Ok(false);
        };
        // Saved first, so that a search that fails or dies is not started over and over.
        let before = self.searched.clone();
        let mut searched = before
            .clone()
            .filter(|s| s.pin == *pin)
            .map_or_else(Vec::new, |s| s.failures);
        searched.extend(failures.iter().cloned());
        self.searched = Some(Searched {
            pin: pin.clone(),
            failures: searched,
        });
        self.save(ctx);

        let gave_way = self.search_failures(ctx, &record, &response, &failures)?;
        if gave_way.is_some() {
            self.searched = before;
            self.save(ctx);
        }
        Ok(gave_way != Some(GaveWay::Train))
    }

    fn search_failures(
        &mut self,
        ctx: &Context,
        record: &Record,
        response: &Response,
        failures: &[ResultKey],
    ) -> Result<Option<GaveWay>> {
        let pin = &record.pin;
        let groups = self.cut_landings(ctx, record, response)?;
        let Some(cut) = groups.last().and_then(|landing| landing.last()) else {
            return Ok(None);
        };
        // The host that found the failures has stored the listings that name them.
        let Some(head) = self.work.cached_checks(ctx, &pin.head)? else {
            return Ok(None);
        };
        let checks: Vec<&TipCheck> = head
            .listing
            .checks
            .iter()
            .filter(|check| !check.machine_relative && failures.contains(&check.key))
            .collect();
        let mut order = search_order(checks, &groups);
        if order.is_empty() {
            return Ok(None);
        }
        // Each helper starts with another family, so that two of them share the work.
        let helpers = &ctx.config.train.helpers;
        let place = helpers
            .iter()
            .position(|name| name.eq_ignore_ascii_case(&self.host))
            .unwrap_or(0);
        let families = order.len();
        order.rotate_left(place % families);

        let limit = ctx.clock.now().plus_seconds(TRAIN_SEARCH_SECONDS);
        let gave_way = Cell::new(None);
        for family in order {
            crate::steps::step(format!(
                "searching for the culprits of {} failures of {} on train {}",
                family.len(),
                family[0].family,
                pin.train.0
            ));
            self.during_search(ctx, &pin.head, failures.to_vec(), limit, |v| {
                let watch = Watch {
                    lane: Lane::Beside,
                    found: &mut |_| Ok(()),
                    stop: &|| {
                        if gave_way.get().is_none() {
                            gave_way.set(v.must_give_way(ctx, pin));
                        }
                        gave_way.get().is_some()
                    },
                };
                v.watch_bisection(ctx, &record.expected_master, cut, &family, &groups, watch)
            })?;
            if gave_way.get().is_some() {
                break;
            }
        }
        Ok(gave_way.get())
    }

    fn must_give_way(&self, ctx: &Context, pin: &Pin) -> Option<GaveWay> {
        if self.work.replay_waits()
            || train_moved(ctx, pin).is_some()
            || self.train_needs(ctx, |_| true).is_some()
        {
            return Some(GaveWay::Train);
        }
        matches!(take(ctx, &self.host), Ok(Some(_))).then_some(GaveWay::Batch)
    }

    /// The verdicts any machine has stored for `names` at `at`, for a step that narrows a train's
    /// culprit search. A check run otherwise repeats a failure another machine stored, which
    /// means building the commit. Empty outside a train's search, and for checks whose listing no
    /// machine has kept.
    pub(in crate::tip) fn stored_verdicts(
        &self,
        ctx: &Context,
        at: &Commit,
        names: &[CheckName],
    ) -> HashMap<CheckName, Outcome> {
        if !self.searching_train() {
            return HashMap::new();
        }
        let _reading = self
            .reading_stored
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let stored = || -> Result<HashMap<CheckName, Outcome>> {
            let Some(cached) = self.work.cached_checks(ctx, at)? else {
                return Ok(HashMap::new());
            };
            let local = self.local_platform(ctx);
            let keys: Vec<ResultKey> = cached
                .listing
                .checks
                .into_iter()
                .filter(|check| !check.machine_relative && names.contains(&check.check))
                .map(|check| check.key)
                .filter(|key| key.platform.is_none() || key.platform == local)
                .collect();
            if keys.is_empty() {
                return Ok(HashMap::new());
            }
            Ok(ctx
                .hub
                .lookup(&keys)?
                .into_iter()
                .zip(keys)
                .filter_map(|(hit, key)| Some((hit?, key)))
                .filter(|(hit, key)| {
                    hit.key == *key && matches!(hit.outcome, Outcome::Pass | Outcome::Fail)
                })
                .map(|(hit, key)| (key.check, hit.outcome))
                .collect())
        };
        stored().unwrap_or_else(|error| {
            eprintln!("ignite: tip {at}: stored verdicts not read: {error}");
            HashMap::new()
        })
    }
}
