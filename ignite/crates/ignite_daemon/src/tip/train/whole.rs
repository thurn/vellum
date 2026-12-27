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
//! Full validation lists every family whole before promotion. A budgeted train lists the
//! files it edits, with the groups of its witnesses and of open regressions.
//! The rest waits for the sweeps, as every check does that a train defers.
//! Trains that run back to back leave no time for a sweep, so a round lists the family whole
//! once its last whole listing is [`TRAIN_WHOLE_S`] old. The sweep after that train uses the
//! listing it kept.
//!
//! Until 2026-12-25 only a sweep's whole listing counted, so with no recent sweep every
//! generation of every train listed the family whole. One was made from 8:35 to 8:54 PM Pacific
//! that day for train 45. Train 46 made another from 9:11 to 9:29 PM, and its first round ended
//! at 9:38 PM, when its generation changed. Now a whole listing kept in the last
//! [`TRAIN_REUSE_S`] serves the rounds of later generations and trains, whichever round made it.
//! The machine's store of listings holds its time, so it counts even when the round that made it
//! was stopped or the daemon restarted. It does not count for the sweeps, which must still run the
//! checks that the train deferred.
//!
//! A sweep that listed a family in part has not swept `master` for it. The sweep is due again at
//! the same `master` when the family's whole listing is, and a failure is searched for from the
//! last `master` at which the family was swept whole.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::Evidence;
use ignite_core::traits::Result;
use serde::{Deserialize, Serialize};

use super::super::{TipSet, TipVerifier};
use crate::server::Context;

/// How long a whole listing of a costly family serves the sweeps after it.
const WHOLE_EVERY_S: f64 = 12.0 * 3600.0;

/// How old the last whole listing may grow before a train's round makes one. It leaves 6 hours
/// for that train to ship and be swept before a check waits past the 24-hour verdict bound.
const TRAIN_WHOLE_S: f64 = 18.0 * 3600.0;

/// How long a whole listing that no sweep made spares a train's rounds another one. It is half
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

    /// Records that a sweep ended at a `master` with the families in `partial` listed in part.
    /// `previous` is the `master` swept to the end before it.
    pub(super) fn swept(&mut self, previous: Option<&Commit>, partial: BTreeSet<String>) {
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

    /// The files a sweep of `master` lists each costly family for: those edited since the last
    /// `master` swept, or since the family's last whole listing if that is later. A family that
    /// is due to be listed whole, or whose edits cannot be read, has no entry.
    pub(super) fn edited_since_swept(
        &self,
        ctx: &Context,
        master: &Commit,
    ) -> BTreeMap<String, Vec<String>> {
        let now = ctx.clock.now();
        let canonical = self.canonical_platform(ctx).is_some();
        let mut edited = BTreeMap::new();
        for family in self.work.costly_listings() {
            if canonical && !self.whole.recent(&family, now, WHOLE_EVERY_S) {
                continue;
            }
            let whole = self.whole.listed.get(&family).map(|(commit, _)| commit);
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
    /// it edits. A family that no sweep has listed whole for [`TRAIN_WHOLE_S`] and nothing else
    /// has for [`TRAIN_REUSE_S`], or any family when the edits cannot be read, has no entry and
    /// is listed whole.
    pub(in crate::tip) fn edited_in_train(
        &self,
        ctx: &Context,
        base: &Commit,
        head: &Commit,
    ) -> BTreeMap<String, Vec<String>> {
        let now = ctx.clock.now();
        // A recent listing on another tree cannot prove that an unedited file still works
        // with the integrated changes. An empty map requests whole listings for every family.
        if ctx.config.train.full_validation() {
            return BTreeMap::new();
        }
        let mut families = self.work.costly_listings();
        families.retain(|family| {
            let kept = || self.work.listed_whole_at(family);
            self.whole.recent(family, now, TRAIN_WHOLE_S)
                || kept().is_some_and(|at| now.seconds_since(at) < TRAIN_REUSE_S)
        });
        if families.is_empty() {
            return BTreeMap::new();
        }
        match self.work.changed_paths(ctx, base, head) {
            Ok(paths) => families.into_iter().map(|f| (f, paths.clone())).collect(),
            Err(error) => {
                eprintln!(
                    "ignite: the train at {head} lists every family whole: its edits since \
                     {base} cannot be read: {error}"
                );
                BTreeMap::new()
            }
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
