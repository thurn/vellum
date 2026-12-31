//! Which families a round lists only for some files, because their `list` does their checks' work
//! (`list_cpu_seconds`).
//!
//! For the game's recordings such a listing plays every card. It took 4,200 to 6,600 CPU seconds
//! on 2026-12-24 and 10,300 a day later, because it grows with every card. Tip verification made
//! one about once an hour, 22.5 CPU-hours a day. Sweeps of `master` then listed the family whole
//! once in 6 hours for each verifier, but it still took 50.9 CPU-hours in the 24 hours to
//! 6:30 PM Pacific on 2026-12-25. Each generation of a train listed it whole, and so did a helper's
//! sweeps, whose listings ran into the hang limit after 40 minutes, recorded nothing and were
//! started again by the next sweep.
//!
//! Now only the sweeps of a canonical verifier list such a family whole, when none of them
//! finished a whole listing in the last [`WHOLE_EVERY_S`]. Every other sweep lists the files
//! edited since the last `master` it swept, whose earlier edits have their verdicts. A listing
//! kept for the exact inputs of `master` costs nothing and is always used whole.
//!
//! Full validation lists every family whole before promotion. The rounds of a budgeted train
//! list only the files it edits, with the groups of its witnesses and of open regressions.
//! The rest waits for the sweeps, as every check does that a train defers.
//!
//! Trains that run back to back leave no time for a sweep. So once the last whole listing is
//! [`TRAIN_WHOLE_S`] old, the round in which a train's first generation passes here makes one at
//! the train's head, after it has posted its evidence (see [`TipVerifier::list_whole_after`]). It
//! stops when the train needs this machine. The sweep after that train uses the listing.
//!
//! Until December 28, 2026 the listing was part of the round, in any generation. That day the
//! repair of train 58 began its third generation 18.4 hours after the last whole listing. Its
//! round played 26,702 cards for 37 minutes before it could run its 128 checks, and ended after
//! the train's deadline.
//!
//! A whole listing kept in the last [`TRAIN_REUSE_S`] spares later trains another one,
//! whichever round made it. The machine's store of listings holds its time, so it counts even
//! when the round that made it was stopped or the daemon restarted. It does not count for the
//! sweeps, which must still run the checks that the train deferred.
//!
//! The adapter keeps what each card played under the hash of the program, so a stopped listing
//! goes on where it ended only at the same commit. On December 28 trains stopped the whole
//! listings of four sweeps, 8.4 CPU-hours of them, and a sweep of a newer `master` started again
//! with the first card. Now such a sweep goes on at the `master` it began with until it is
//! finished, for at most [`WHOLE_EVERY_S`]. While it lists, only work that needs this machine
//! stops it, and not a portable batch, which another machine runs.
//!
//! A sweep that listed a family in part has not swept `master` for it. The sweep is due again at
//! the same `master` when the family's whole listing is, and a failure is searched for from the
//! last `master` at which the family was swept whole.
//!
//! A sweep runs no check until every family it covers is listed. On December 30, 2026, between
//! 7:30 AM and 12:00 PM Pacific, the listings of `script` took most of the sweeps on three
//! machines, 78 of the 86 minutes of one of them. Trains ended those sweeps before
//! `client-interface`, listed long before, had run a check, and it went over 24 hours without a
//! verdict. So when another family has waited longer, and more than half the verdict bound, the
//! sweep first lists and runs everything but the costly families. The next round at the same
//! `master` lists those (see [`TipVerifier::postponed_listings`]).
//!
//! While the newest `master` has such overdue families, no sweep goes back to an earlier `master`
//! to finish a whole listing. Until that evening a verifier did go back, and then left the listing
//! out there too, so it went on sweeping a `master` that was no longer shipped.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Evidence, Pin};
use ignite_core::traits::Result;
use serde::{Deserialize, Serialize};

use super::super::candidate::Selected;
use super::super::{FamilyFilter, ListingPhase, TipOutcome, TipSet, TipVerifier};
use super::after::{UNRECORDED_AGE_S, measured_verdicts, runs_on};
use crate::server::Context;

/// How long a whole listing of a costly family serves the sweeps after it.
const WHOLE_EVERY_S: f64 = 12.0 * 3600.0;

/// How old the last whole listing may grow before a train's first generation makes one. It leaves
/// 6 hours for that train to ship and be swept before a check waits past the 24-hour verdict
/// bound.
const TRAIN_WHOLE_S: f64 = 18.0 * 3600.0;

/// How long a whole listing that no sweep made spares a train another one. It is half
/// of the 6 hours that [`TRAIN_WHOLE_S`] leaves, so when no sweep follows the first train that
/// listed the family whole, another train still does so before the verdict bound.
const TRAIN_REUSE_S: f64 = 3.0 * 3600.0;

/// What a verifier remembers of the costly families it sweeps.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(in crate::tip) struct WholeListings {
    /// The commit and time of each family's last whole listing.
    listed: BTreeMap<String, (Commit, Timestamp)>,
    /// The families that the sweep at the last swept `master` listed in part, each with the last
    /// `master` swept whole for it, if any.
    behind: BTreeMap<String, Option<Commit>>,
    /// The `master` at which a sweep began to list a family whole and has not finished, and when
    /// it began.
    making: Option<(Commit, Timestamp)>,
    /// The `master` at which a sweep ran every check but those of the costly families, whose
    /// listing it postponed. The next sweep there lists them.
    others_swept: Option<Commit>,
}

impl WholeListings {
    /// Whether `family` was listed whole in the last `within_s` seconds.
    fn recent(&self, family: &str, now: Timestamp, within_s: f64) -> bool {
        let listed = self.listed.get(family);
        listed.is_some_and(|(_, at)| now.seconds_since(*at) < within_s)
    }

    /// Whether a family swept in part at the last swept `master` is due to be listed whole.
    fn due(&self, now: Timestamp) -> bool {
        let mut behind = self.behind.keys();
        behind.any(|family| !self.recent(family, now, WHOLE_EVERY_S))
    }

    /// The `master` of a sweep that began a whole listing and has not finished. After
    /// [`WHOLE_EVERY_S`] the sweep starts again at the newest `master`, so that a sweep that
    /// cannot finish does not keep this machine from newer commits.
    fn making(&self, now: Timestamp) -> Option<&Commit> {
        let (commit, began) = self.making.as_ref()?;
        (now.seconds_since(*began) < WHOLE_EVERY_S).then_some(commit)
    }

    /// Records that a sweep ended at a `master` with the families in `partial` listed in part.
    /// `previous` is the `master` swept to the end before it.
    pub(super) fn swept(&mut self, previous: Option<&Commit>, partial: BTreeSet<String>) {
        self.making = None;
        self.behind.retain(|family, _| partial.contains(family));
        for family in partial {
            let entry = self.behind.entry(family);
            entry.or_insert_with(|| previous.cloned());
        }
    }

    /// The last `master` swept whole for `family`: `swept`, the last one swept, unless that sweep
    /// listed the family in part.
    pub(super) fn last_swept<'a>(
        &'a self,
        family: &str,
        swept: Option<&'a Commit>,
    ) -> Option<&'a Commit> {
        self.behind.get(family).map_or(swept, Option::as_ref)
    }
}

impl TipVerifier {
    /// Whether this verifier swept a costly family only in part at the last swept `master` and
    /// is due to list it whole.
    pub(super) fn whole_listing_due(&self, ctx: &Context) -> bool {
        self.canonical_platform(ctx).is_some() && self.whole.due(ctx.clock.now())
    }

    /// Whether a listing for `edited` holds a costly family whole.
    pub(super) fn lists_whole(&self, edited: &BTreeMap<String, Vec<String>>) -> bool {
        let families = self.work.costly_listings();
        families.iter().any(|family| !edited.contains_key(family))
    }

    /// The costly families that a sweep of `master` leaves to its next round, because a family
    /// that this machine sweeps has waited longer for a verdict, and more than half the bound.
    /// A costly family has waited at least since its last whole listing here: the hub measures it
    /// over the few checks that the newest train listed, so its verdict there looks recent.
    /// The hub measures the waits once an hour, so a round that ran the other families is
    /// remembered: the round after it at the same `master` postpones nothing.
    pub(super) fn postponed_listings(&self, ctx: &Context, master: &Commit) -> BTreeSet<String> {
        let costly = self.work.costly_listings();
        if costly.is_empty() || self.whole.others_swept.as_ref() == Some(master) {
            return BTreeSet::new();
        }
        let ages = measured_verdicts(ctx);
        let half_bound = ctx.clock.now().plus_seconds(-UNRECORDED_AGE_S);
        let overdue = ages
            .iter()
            .filter(|(family, since)| {
                !costly.contains(*family)
                    && **since < half_bound
                    && runs_on(ctx, &self.host, family)
            })
            .map(|(_, since)| *since)
            .min();
        let Some(overdue) = overdue else {
            return BTreeSet::new();
        };
        costly
            .into_iter()
            .filter(|family| {
                let measured = ages.get(family).copied().unwrap_or(half_bound);
                let whole = self.whole.listed.get(family).map(|(_, at)| *at);
                overdue < whole.map_or(measured, |at| measured.min(at))
            })
            .collect()
    }

    /// Remembers that a sweep of `master` ran every check but those of the costly families it
    /// postponed.
    pub(super) fn note_others_swept(&mut self, ctx: &Context, master: &Commit) {
        self.whole.others_swept = Some(master.clone());
        self.save(ctx);
    }

    /// Remembers that the sweep of `master` makes a whole listing, before it starts, so that a
    /// later round goes on with it even if this process is killed.
    pub(super) fn begin_whole_listing(&mut self, ctx: &Context, master: &Commit) {
        let now = ctx.clock.now();
        if self.whole.making(now) != Some(master) {
            self.whole.making = Some((master.clone(), now));
            self.save(ctx);
        }
    }

    /// The earlier `master` at which this verifier's sweep began a whole listing and has not
    /// finished, now that `master` is newer. There is none while a sweep of `master` would
    /// postpone the listing: the families that have waited longer are owed verdicts at `master`,
    /// and going back without making the listing would never finish it.
    pub(super) fn unfinished_whole_sweep(&self, ctx: &Context, master: &Commit) -> Option<Commit> {
        self.canonical_platform(ctx)?;
        let making = self.whole.making(ctx.clock.now())?;
        let earlier = making != master && ctx.git.is_ancestor(making, master).unwrap_or(false);
        (earlier && self.postponed_listings(ctx, master).is_empty()).then(|| making.clone())
    }

    /// The files a sweep of `master` lists each costly family for: those edited since the last
    /// `master` swept, or since the family's last whole listing if that is later. A family that
    /// is due to be listed whole, or whose edits cannot be read, has no entry. Neither has one
    /// that this sweep listed whole at `master` in an earlier round: its kept listing is used.
    pub(super) fn edited_since_swept(
        &self,
        ctx: &Context,
        master: &Commit,
    ) -> BTreeMap<String, Vec<String>> {
        let now = ctx.clock.now();
        let canonical = self.canonical_platform(ctx).is_some();
        let mut edited = BTreeMap::new();
        for family in self.work.costly_listings() {
            let whole = self.whole.listed.get(&family).map(|(commit, _)| commit);
            let resumed = whole == Some(master) && self.whole.making(now) == Some(master);
            if canonical && (resumed || !self.whole.recent(&family, now, WHOLE_EVERY_S)) {
                continue;
            }
            let from = match (whole, self.swept.as_ref()) {
                (Some(whole), Some(swept)) => {
                    let later = ctx.git.is_ancestor(whole, swept).unwrap_or(false);
                    Some(if later { swept } else { whole })
                }
                (whole, swept) => whole.or(swept),
            };
            // A helper that has swept nothing yet leaves the family to the canonical verifier.
            let paths = from.map_or_else(|| Ok(Some(Vec::new())), |f| self.edits(ctx, f, master));
            match paths {
                Ok(Some(paths)) => {
                    edited.insert(family, paths);
                }
                // `master` no longer holds that commit.
                Ok(None) if canonical => {}
                Ok(None) => {
                    edited.insert(family, Vec::new());
                }
                Err(error) => {
                    eprintln!("ignite: the edits to {family} at {master} cannot be read: {error}");
                    if !canonical {
                        edited.insert(family, Vec::new());
                    }
                }
            }
        }
        edited
    }

    /// The paths edited after `from` up to `to`, or `None` when `from` is no ancestor of `to`.
    fn edits(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Option<Vec<String>>> {
        if from == to {
            return Ok(Some(Vec::new()));
        }
        if !ctx.git.is_ancestor(from, to)? {
            return Ok(None);
        }
        self.work.changed_paths(ctx, from, to).map(Some)
    }

    /// The files a round of the train from `base` to `head` lists each costly family for: those
    /// it edits, however old the last whole listing is. With full validation no family has an
    /// entry, and each is listed whole. Edits that cannot be read are an error, and the round is
    /// tried again.
    pub(in crate::tip) fn edited_in_train(
        &self,
        ctx: &Context,
        base: &Commit,
        head: &Commit,
    ) -> Result<BTreeMap<String, Vec<String>>> {
        // A recent listing on another tree cannot prove that an unedited file still works
        // with the integrated changes. An empty map requests whole listings for every family.
        let families = self.work.costly_listings();
        if ctx.config.train.full_validation() || families.is_empty() {
            return Ok(BTreeMap::new());
        }
        let paths = self.work.changed_paths(ctx, base, head)?;
        Ok(families.into_iter().map(|f| (f, paths.clone())).collect())
    }

    /// The costly families that no sweep has listed whole for [`TRAIN_WHOLE_S`] and nothing else
    /// has for [`TRAIN_REUSE_S`].
    fn due_in_train(&self, now: Timestamp) -> BTreeSet<String> {
        let mut families = self.work.costly_listings();
        families.retain(|family| {
            let kept = || self.work.listed_whole_at(family);
            !self.whole.recent(family, now, TRAIN_WHOLE_S)
                && kept().is_none_or(|at| now.seconds_since(at) >= TRAIN_REUSE_S)
        });
        families
    }

    /// Makes the whole listings that are due once the round of a train's first generation has
    /// passed and its evidence is posted, so no check of the train waits for them. A generation
    /// that a repair, a revert or an undo started makes none, because it is nearer to the train's
    /// deadline. Neither does a verifier whose sweep has one to finish. The listing changes
    /// nothing in the round's outcome: the machine keeps it for the sweep after the train.
    pub(in crate::tip) fn list_whole_after(
        &self,
        ctx: &Context,
        selected: &Selected,
        outcome: &Result<TipOutcome>,
    ) {
        let first = |pin: &Pin| pin.generation == 1;
        if !matches!(outcome, Ok(TipOutcome::TrainChecked))
            || selected.recovery.is_some()
            || !selected.pin.as_ref().is_some_and(first)
            || ctx.config.train.full_validation()
        {
            return;
        }
        let now = ctx.clock.now();
        let due = self.due_in_train(now);
        // The train can ship as soon as the last platform passes, and this machine may be the
        // one that ships it.
        if due.is_empty()
            || self.whole.making(now).is_some()
            || self.work.replay_waits()
            || self.train_waiting_for(ctx, false).is_some()
        {
            return;
        }
        let head = &selected.commit;
        let families = due.iter().cloned().collect::<Vec<_>>().join(", ");
        crate::steps::step(format!("listing every check of {families} at {head}"));
        let filter = FamilyFilter::Required(&due, None);
        let ended = self.list_unless_needed(ctx, true, false, || {
            self.candidate_checks_for(ctx, head, ListingPhase::Other, filter, false)
        });
        match ended {
            Ok(Ok(Ok(_))) => eprintln!("ignite: listed every check of {families} at {head}"),
            Ok(Err(super::yields::ListYield::Train(by))) => eprintln!(
                "ignite: the listing of every check of {families} at {head} yielded to the \
                 train at {by}"
            ),
            Ok(Err(super::yields::ListYield::Replay)) => eprintln!(
                "ignite: the listing of every check of {families} at {head} gave its landing \
                 tree to a waiting replay"
            ),
            Ok(Ok(Err(error))) | Err(error) => eprintln!(
                "ignite: the listing of every check of {families} at {head} ended: {error}"
            ),
        }
    }

    /// The checks a round of the train must name in its listing: its displaced catches and, of the
    /// families in `edited`, those that failed earlier in the train or must run again. A whole
    /// listing can find a failure in a file the train does not edit, and a later partial listing
    /// would leave that check out, so the train could ship without a pass of it.
    pub(super) fn named_in_train(
        &self,
        evidence: &Evidence,
        edited: &BTreeMap<String, Vec<String>>,
    ) -> BTreeSet<CheckName> {
        let attempt = self.train.as_ref().expect("claimed train");
        let mut named: BTreeSet<CheckName> = attempt
            .forced_failures(evidence)
            .into_iter()
            .filter(|check| edited.contains_key(check.family()))
            .cloned()
            .collect();
        named.extend(self.displaced_catches.iter().cloned());
        named
    }

    /// Remembers each costly family that `listing`, just made at `master`, holds whole.
    pub(super) fn note_whole_listings(&mut self, ctx: &Context, master: &Commit, listing: &TipSet) {
        let now = ctx.clock.now();
        for family in self.work.costly_listings() {
            if listing.authoritative_listings.contains_key(&family)
                && !listing.partial.contains(&family)
            {
                self.whole.listed.insert(family, (master.clone(), now));
            }
        }
    }
}
