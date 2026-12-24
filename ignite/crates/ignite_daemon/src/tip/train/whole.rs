//! Which families a sweep of `master` lists only for the files edited since their last whole
//! listing.
//!
//! The `list` of some families does its checks' work (`list_cpu_seconds`). For the game's
//! recordings it plays every card, 4,200 to 6,600 CPU seconds, and tip verification did that
//! about once an hour, 22.5 CPU-hours in the 24 hours to 2:40 PM Pacific on 2026-12-24.
//!
//! A sweep lists such a family whole when none of this verifier's sweeps finished a whole listing
//! of it in the last [`WHOLE_EVERY_S`]. Otherwise it lists the files edited since the commit of
//! that listing. A listing kept for the exact inputs of `master`, such as the one the train made
//! that shipped it, costs nothing and is always used whole.
//!
//! A sweep that listed a family in part has not swept `master` for it. The sweep is due again at
//! the same `master` when the family's whole listing is, and a failure is searched for from the
//! last `master` at which the family was swept whole.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::super::{TipSet, TipVerifier};
use crate::server::Context;

/// How long a whole listing of a costly family serves the sweeps after it. Four whole listings a
/// day leave three chances to miss before a check waits past the 24-hour verdict bound.
const WHOLE_EVERY_S: f64 = 6.0 * 3600.0;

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
    fn recent(&self, family: &str, now: Timestamp) -> Option<&Commit> {
        let (commit, at) = self.listed.get(family)?;
        (now.seconds_since(*at) < WHOLE_EVERY_S).then_some(commit)
    }

    /// Whether a family swept in part at the last swept `master` is due to be listed whole.
    pub(super) fn due(&self, now: Timestamp) -> bool {
        let mut behind = self.behind.keys();
        behind.any(|family| self.recent(family, now).is_none())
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
    /// The files edited up to `master` since the last whole listing of each costly family that
    /// was listed whole recently. A family that is due, or whose edits cannot be read, has no
    /// entry and is listed whole.
    pub(super) fn edited_since_whole(
        &self,
        ctx: &Context,
        master: &Commit,
    ) -> BTreeMap<String, Vec<String>> {
        let now = ctx.clock.now();
        let mut edited = BTreeMap::new();
        for family in self.work.costly_listings() {
            let Some(from) = self.whole.recent(&family, now) else {
                continue;
            };
            let paths = if from == master {
                Ok(Vec::new())
            } else {
                match ctx.git.is_ancestor(from, master) {
                    Ok(true) => self.work.changed_paths(ctx, from, master),
                    Ok(false) => continue,
                    Err(error) => Err(error),
                }
            };
            match paths {
                Ok(paths) => {
                    edited.insert(family, paths);
                }
                Err(error) => eprintln!(
                    "ignite: {family} is listed whole at {master}: its edits since {from} \
                     cannot be read: {error}"
                ),
            }
        }
        edited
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
