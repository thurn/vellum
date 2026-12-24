//! Finds the landings that broke a train's checks, records each with the hub as soon as it is
//! confirmed, and reverts them once the repair window ends.
//!
//! The search ends with the window. Release train 34 (December 23) failed 21 checks at 9:00 PM,
//! and its window ended at 9:30 PM with no culprit confirmed. The search only stopped once it had
//! one, and only between probes, so at 9:45 PM it was still building commits that nothing waited
//! for, on the one machine that could verify the train's next generation.

use std::cell::RefCell;
use std::collections::BTreeMap;

use ignite_core::ids::{CheckName, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{RegressionReport, ResultKey, TrainFailure, TrainRegression};
use ignite_core::tipround::CulpritSearch;
use ignite_core::tipround::shared::train::{Pin, Record, Response};
use ignite_core::traits::{Error, Result};

use super::super::Claim;
use super::super::watch::unless_ended;
use super::Undo;
use crate::server::Context;
use crate::tip::batch::Watch;
use crate::tip::{Culprit, ListingPhase, TipCheck, TipLanding, TipOutcome, TipVerifier, touches};

/// A train can bisect every failing check across a full six-hour cut.
pub(in crate::tip::train) const TRAIN_SEARCH_SECONDS: f64 = 3.0 * 60.0 * 60.0;

/// A culprit the hub has recorded, which waits for the repair window to end.
struct Confirmed<'a> {
    check: &'a TipCheck,
    culprit: Culprit,
    owner: TicketId,
}

/// The failed checks by family, in the order to search them: build checks first, then the
/// family with the fewest landings that could have broken it, because it needs the fewest probes.
pub(in crate::tip::train) fn search_order<'a>(
    checks: Vec<&'a TipCheck>,
    groups: &[TipLanding],
) -> Vec<Vec<&'a TipCheck>> {
    let mut families = BTreeMap::<_, Vec<_>>::new();
    for check in checks {
        families.entry(&check.family).or_default().push(check);
    }
    let mut order: Vec<_> = families.into_values().collect();
    order.sort_by_cached_key(|family| {
        let suspects = groups
            .iter()
            .filter(|landing| family.iter().any(|c| touches(&landing.paths, &c.inputs)))
            .count();
        // A family that no landing touched is searched over the whole cut.
        let suspects = if suspects == 0 {
            groups.len()
        } else {
            suspects
        };
        (!family.iter().any(|c| c.is_build()), suspects)
    });
    order
}

impl TipVerifier {
    /// Searches one check family at a time and reports each culprit as soon as it is confirmed.
    /// When the repair window ends, cancels the probe under way and reverts the culprits
    /// confirmed so far. A round that starts after the window searches only the failures the hub
    /// has already recorded a culprit for, or all of them when no round searched this generation
    /// before, and reverts the first culprit it confirms. On December 23 one search
    /// covered every failure of release train 32 together. A repair moved the train 2 hours and
    /// 22 minutes later, before the search ended, so no culprit was reported and nothing was
    /// reverted at the 30-minute mark.
    pub(super) fn attribute(
        &mut self,
        ctx: &Context,
        lease: &Claim,
        response: &Response,
        record: &Record,
        groups: &[TipLanding],
        failures: &[ResultKey],
    ) -> Result<TipOutcome> {
        let pin = &record.pin;
        let window_over = || record.defer_at.is_some_and(|at| ctx.clock.now() >= at);
        let late = window_over();
        // A broken build is reverted whatever the window says.
        let ended = || !late && record.broken_build.is_none() && window_over();
        let listing = self.candidate_checks(ctx, &pin.head, ListingPhase::All)?;
        self.record_preflight(ctx, &listing);
        let checks: Vec<_> = listing
            .checks
            .iter()
            .filter(|c| c.runnable && failures.contains(&c.key))
            .filter(|c| {
                !late || response.attributed.is_empty() || response.attributed.contains(&c.key)
            })
            .collect();
        let cut = groups
            .last()
            .and_then(TipLanding::last)
            .expect("checked cut");
        let limit = ctx.clock.now().plus_seconds(TRAIN_SEARCH_SECONDS);
        let what = format!("train {}'s culprit search", pin.train.0);
        let confirmed = RefCell::new(Vec::new());
        for family in search_order(checks, groups) {
            if ctx.clock.now() >= limit || ended() {
                break;
            }
            let search = |v: &Self| {
                let watch = Watch {
                    found: &mut |found| {
                        let new = v.report_culprits(ctx, lease, response, pin, &family, found)?;
                        confirmed.borrow_mut().extend(new);
                        Ok(())
                    },
                    stop: &|| ended() || (window_over() && !confirmed.borrow().is_empty()),
                };
                v.watch_bisection(ctx, &record.expected_master, cut, &family, groups, watch)
            };
            // A culprit reaches `confirmed` as soon as the hub has recorded it, so a cancelled
            // search loses only the range it was still narrowing.
            if let Ok(searched) = unless_ended(
                &what,
                |_| ended().then_some(((), "the repair window ended")),
                || self.during_search(ctx, &pin.head, failures.to_vec(), limit, search),
            ) {
                searched?;
            }
            let (ready, waiting): (Vec<_>, Vec<_>) = confirmed
                .take()
                .into_iter()
                .partition(|c| window_over() || record.broken_build.as_ref() == Some(&c.check.key));
            confirmed.replace(waiting);
            if let Some(outcome) = self.undo_confirmed(ctx, record, response, groups, &ready)? {
                return Ok(outcome);
            }
        }
        Ok(TipOutcome::Failed {
            checks: failures.iter().map(|k| k.check.clone()).collect(),
            promoted: None,
        })
    }

    /// Reverts every culprit in `ready` with one commit, because each new head costs the train
    /// a verification. When that commit does not cure all their checks, or there is only one
    /// culprit, reverts the first culprit that can be reverted.
    fn undo_confirmed(
        &self,
        ctx: &Context,
        record: &Record,
        response: &Response,
        groups: &[TipLanding],
        ready: &[Confirmed<'_>],
    ) -> Result<Option<TipOutcome>> {
        for Confirmed { culprit, .. } in ready {
            self.confirm_boundary(ctx, &record.pin.head, culprit, &culprit.suspects)
                .map_err(Error::Conflict)?;
        }
        let bad = |landing: &TipLanding| {
            ready
                .iter()
                .find(|c| landing.last() == Some(&c.culprit.first_bad))
        };
        let undone: Vec<_> = groups
            .iter()
            .filter(|l| bad(l).is_some())
            .cloned()
            .collect();
        if undone.len() > 1
            && Self::safe_history(ctx, &undone).is_ok()
            && let Some(first) = bad(&undone[0])
        {
            let mut checks = vec![first.check];
            checks.extend(
                ready
                    .iter()
                    .map(|c| c.check)
                    .filter(|c| c.check != first.check.check),
            );
            if let Some(target) = self.test_undo(ctx, &record.pin.head, &checks, &undone)? {
                let sources = undone
                    .iter()
                    .filter_map(TipLanding::last)
                    .cloned()
                    .collect();
                let undo = Undo { target, sources };
                let (key, owner) = (&first.check.key, first.owner.clone());
                return self.publish_undo(ctx, record, undo, key, owner).map(Some);
            }
        }
        for Confirmed {
            check,
            culprit,
            owner,
        } in ready
        {
            if let Some(undo) =
                self.smallest_undo(ctx, record, response, groups, check, &culprit.first_bad)?
            {
                return self
                    .publish_undo(ctx, record, undo, &check.key, owner.clone())
                    .map(Some);
            }
        }
        Ok(None)
    }

    /// Records with the hub the landing that broke each check in `found`, once the check fails
    /// again at the head, and returns those culprits with the tickets that own the failures. A
    /// search that did not end at one landing that can be reverted records nothing.
    fn report_culprits<'a>(
        &self,
        ctx: &Context,
        lease: &Claim,
        response: &Response,
        pin: &Pin,
        family: &[&'a TipCheck],
        mut found: Vec<(CheckName, Culprit)>,
    ) -> Result<Vec<Confirmed<'a>>> {
        found.retain(|(_, culprit)| {
            matches!(culprit.search, CulpritSearch::Bisected { .. })
                && matches!(culprit.suspects.as_slice(), [landing] if landing.ticket.is_some())
                && !response
                    .dispositions
                    .iter()
                    .any(|d| d.source == culprit.first_bad)
        });
        if found.is_empty() {
            return Ok(Vec::new());
        }
        let names: Vec<_> = found.iter().map(|(name, _)| name.clone()).collect();
        let runs = self.try_probe(ctx, &pin.head, &names, true)?;
        let mut confirmed = Vec::new();
        for (name, culprit) in found {
            let Some(check) = family.iter().copied().find(|c| c.check == name) else {
                continue;
            };
            let Some(run) = runs.iter().find(|r| {
                r.check == name
                    && r.outcome == Outcome::Fail
                    && r.input_hash.as_ref() == Some(&check.key.hash)
                    && r.failure_key.as_ref().is_none_or(|k| k == &check.key)
            }) else {
                continue;
            };
            let report = RegressionReport {
                check: name,
                first_bad: culprit.first_bad.clone(),
                last_good: culprit.last_good.clone(),
                caused_by: culprit.suspects[0].ticket.clone(),
                suspects: vec![],
                output: crate::tip::tail(
                    run.output.as_deref().unwrap_or_default(),
                    &self.own_outputs,
                ),
                search: Some(culprit.search.clone()),
                found_by: ignite_core::protocol::hub::FoundBy::TipVerification,
                detected_at: Some(pin.head.clone()),
                platform: check.key.platform,
            };
            let filed = lease.with_lease(ctx, |lease| {
                ctx.hub.train_regression(&TrainRegression {
                    lease,
                    failure: TrainFailure::Check {
                        result: check.key.clone(),
                        report: Box::new(report),
                    },
                })
            })?;
            confirmed.push(Confirmed {
                check,
                culprit,
                owner: filed.ticket,
            });
        }
        Ok(confirmed)
    }
}
