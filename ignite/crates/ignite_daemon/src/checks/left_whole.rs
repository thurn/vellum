//! Families that a cloud container, a landing or an `ignite check` does not list whole.
//!
//! A family whose `list` does its checks' work costs more with every check added. On 2026-12-23
//! such a listing took 3,800 to 5,400 CPU seconds, and a container with 4 cores never finished
//! one: 11 were stopped in two days, each at the 30-minute hang limit and without a verdict, and
//! the next command started it again. A command that is always stopped never records a pass, so
//! its limit never grew either.
//!
//! A family declares that cost as `list_cpu_seconds`. A container that would need more than half
//! the hang limit for it leaves the family to tip verification, whose machines list it whole,
//! and says so. A container still lists part of the family: the files a change edits
//! (`gate_list_paths`) or the groups that check names start with (`list_groups`).
//!
//! On a fleet machine such a listing finishes, but a landing waits for it. On 2026-12-24 one
//! landing spent 10, 20, 12 and 32 minutes of its gates on it and lost its turn to other
//! landings meanwhile. So a landing and an `ignite check` leave the family in the same way on
//! any machine, when its listing alone costs more CPU than `[gate] total_cpu_minutes` lets a
//! whole gate spend. `ignite test` and a landing that retires a deleted check still list it
//! whole on the fleet.
//!
//! Tip verification listed such a family about once an hour: 22.5 CPU-hours in the 24 hours to
//! 2:40 PM Pacific on 2026-12-24. Now a `tip` run of named checks, such as a culprit search,
//! lists only their groups unless a listing is kept for the tree's inputs, and only
//! the canonical verifier's sweeps of `master` list the whole family, once in 12 hours (see
//! `crate::tip`'s `train/whole.rs`).

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::CheckName;
use ignite_core::manifest::Family;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;

use super::execute::LIST;
use super::named::group_scopes;
use super::{CheckRun, Checks, OpenTree, RunOptions, hang_limit_s};
use crate::server::Context;

/// The share of the hang limit a whole listing may be expected to take. A container's cores are
/// shared with the other commands of a gate: the stopped listings got under 3 of the 4.
const LIMIT_SHARE: f64 = 0.5;

impl Checks {
    /// Whether a run with `options` leaves the whole of `family` to tip verification: this
    /// machine is a container that could not list it, or the run is a gate that it costs more
    /// than.
    pub(super) fn leaves_whole(
        &self,
        ctx: &Context,
        name: &str,
        family: &Family,
        options: &RunOptions,
    ) -> bool {
        let allowed_s = ctx.config.gate.total_cpu_minutes.saturating_mul(60);
        let gates = matches!(options.verb.as_str(), "land" | "check");
        gates
            && family
                .list_cpu_seconds
                .is_some_and(|cpu_s| u64::from(cpu_s) > allowed_s)
            || self.cannot_list_whole(ctx, name, family)
    }

    /// Whether this machine is a cloud container that could not list the whole of `family`.
    pub(super) fn cannot_list_whole(&self, ctx: &Context, name: &str, family: &Family) -> bool {
        let (Some(cpu_s), true) = (family.list_cpu_seconds, crate::land::publish::is_cloud(ctx))
        else {
            return false;
        };
        let cores = ctx.config.pool.cloud.as_ref().map_or(1, |c| c.cores.max(1));
        #[allow(clippy::cast_precision_loss)]
        let limit_s = hang_limit_s(self.cache.slowest_pass(name, LIST)) as f64;
        f64::from(cpu_s) / f64::from(cores) > limit_s * LIMIT_SHARE
    }

    /// Takes each family that would have to be listed whole here out of `among`, before a
    /// product is built to list it, and names it in `run`. `served` says which families a kept
    /// listing answers, and `leaves` which families this run does not list whole.
    pub(super) fn leave_whole_lists(
        tree: &OpenTree,
        among: &mut Vec<(&str, &Family)>,
        scopes: &BTreeMap<String, Vec<String>>,
        run: &mut CheckRun,
        served: impl Fn(&str) -> bool,
        leaves: impl Fn(&str, &Family) -> bool,
    ) {
        among.retain(|&(name, family)| {
            let leave = !served(name)
                && tree.gate_paths.get(name).is_none()
                && !scopes.contains_key(name)
                && leaves(name, family);
            if leave {
                run.leave_whole(name);
            }
            !leave
        });
    }

    /// The families whose whole listing is costly and that can list the files a change edits
    /// alone, which a sweep of `master` does not list whole each time.
    pub(crate) fn costly_listings(&self) -> BTreeSet<String> {
        self.settings
            .manifest
            .families
            .iter()
            .filter(|(_, declared)| {
                let family = &declared.family;
                family.list_cpu_seconds.is_some() && !family.gate_list_paths.is_empty()
            })
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// When this machine last stored a whole listing of `family`, whichever command made it. A
    /// listing is stored as soon as its family is listed, so this outlives a round that was
    /// stopped later and a restart of the daemon. A partial listing is never stored.
    pub(crate) fn listed_whole_at(&self, family: &str) -> Option<Timestamp> {
        self.cache.newest_listing_at(family)
    }

    /// `scopes` with the groups of `checks` for each family that is not listed whole here, so
    /// that a check asked for by its name still runs. A listing of the files a change edits then
    /// holds those groups too. A `tip` run lists only the groups of any family whose whole
    /// listing is costly, unless a listing of the family is kept.
    pub(super) fn scopes_with<'a>(
        &self,
        ctx: &Context,
        scopes: &BTreeMap<String, Vec<String>>,
        checks: impl Iterator<Item = &'a CheckName>,
        options: &RunOptions,
    ) -> BTreeMap<String, Vec<String>> {
        let mut scopes = scopes.clone();
        let mut names: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for check in checks {
            names
                .entry(check.family())
                .or_default()
                .push(check.as_str());
        }
        for (name, family) in self.families() {
            let costly = options.class == Class::Tip && family.list_cpu_seconds.is_some();
            if let Some(words) = names.get(name)
                && (costly || self.leaves_whole(ctx, name, family, options))
            {
                scopes.extend(group_scopes(self, words));
            }
        }
        scopes
    }
}

impl CheckRun {
    /// Whether a family has no listing in this run, so a name that matched nothing may be its.
    pub(super) fn left_unlisted(&self) -> bool {
        !self.incomplete_families.is_empty()
            || !self.listing_build_failures.is_empty()
            || !self.left_whole.is_empty()
    }

    /// Records that `family` was not listed here and is left to tip verification.
    pub(super) fn leave_whole(&mut self, family: &str) {
        for list in [&mut self.left_whole, &mut self.cold_families] {
            if !list.iter().any(|name| name == family) {
                list.push(family.to_owned());
            }
        }
    }

    /// What a reply says of the families left unlisted because listing them takes too long here.
    pub(super) fn left_whole_line(&self) -> Option<(String, String)> {
        let first = self.left_whole.first()?;
        Some((
            "left".to_owned(),
            format!(
                "{} not listed: listing every check costs more than this command may spend here; \
                 tip verification runs them all, and `ignite test {first}:<group>/` runs one \
                 group here",
                self.left_whole.join(", ")
            ),
        ))
    }
}
