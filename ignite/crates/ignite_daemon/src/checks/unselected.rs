//! Families the landing gate does not list, because nothing could make it run a check of theirs.
//!
//! A family whose `stage` is not `gate` is left to the next stage: the gate never chooses its
//! checks by score, nor as a recent product catch (`ignite_core::gate`). Listing such a family
//! still ran its adapter, and built what its listing needs, on every landing its inputs touched:
//! the `doctests` and `allocations` families were listed only to hold all their checks back.
//!
//! The gate still lists such a family when anything could force one of its checks to run, or
//! when only a listing can tell.

use std::collections::BTreeSet;

use ignite_core::inputs::ChangedPaths;
use ignite_core::manifest::{Adapter, Family, Stage};
use ignite_core::protocol::Class;
use ignite_core::protocol::delegation::is_relative_file;

use super::scope::GateChanges;
use super::{CheckRun, Checks, OpenTree, RunOptions, plan};
use crate::server::Context;

/// Every path, including the old side of a move, must be below the same
/// immediate child of a declared parent. A file directly in the parent
/// identifies no child, and an empty diff proves nothing.
fn single_child(parents: &[String], paths: &[String]) -> bool {
    let Some(first) = paths.first() else {
        return false;
    };
    parents.iter().any(|parent| {
        let Some((child, _)) = first
            .strip_prefix(parent)
            .and_then(|rest| rest.strip_prefix('/'))
            .and_then(|rest| rest.split_once('/'))
        else {
            return false;
        };
        let prefix = format!("{parent}/{child}/");
        paths
            .iter()
            .all(|path| path.starts_with(&prefix) && is_relative_file(path))
    })
}

impl Checks {
    /// Takes out of `among` each family that this gate could run no check of, and names it in
    /// `run`. A train's round selects its own families, and a tip run lists what it verifies.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn leave_unselectable<'a>(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &mut Vec<(&'a str, &'a Family)>,
        changes: &GateChanges<'_>,
        catches: &plan::GateCatches,
        options: &RunOptions,
        run: &mut CheckRun,
    ) {
        if tree.train.is_some() || options.class == Class::Tip {
            return;
        }
        let mut index = None;
        // The first component of every path in the tree or the change.
        let mut roots: Option<BTreeSet<&str>> = None;
        among.retain(|&(name, family)| {
            let candidate =
                changes.cold.contains(name) && single_child(&family.gate_skip_under, changes.paths);
            if family.stage == Stage::Gate && !candidate {
                return true;
            }
            let roots = roots.get_or_insert_with(|| {
                let paths = tree.tracked.iter().chain(changes.paths);
                paths.filter_map(|p| p.split('/').next()).collect()
            });
            let required = family.always_for(changes.paths)
                || family.forces_builds(changes.paths)
                || !family.touched_gate_inputs(changes.paths).is_empty()
                || family.own_inputs_run_in_gate
                || family.digest_changes_run_in_gate
                || changes.need_listing(name, family)
                || changes.repairs(name)
                || catches.regressions.iter().any(|(check, ticket)| {
                    check.family() == name && options.ticket.as_ref() == Some(ticket)
                })
                || ctx.config.rules.protected.iter().any(|entry| {
                    entry == name || entry.split_once(':').is_some_and(|(f, _)| f == name)
                });
            // Only substitute the manifest promise for an absent listing. Keep
            // the ordinary gate whenever we have evidence of a possible reader.
            let may_run = if required {
                true
            } else if candidate {
                let index = index.get_or_insert_with(|| ChangedPaths::new(changes.paths));
                family
                    .list_inputs
                    .iter()
                    .any(|path| index.any_matches(path))
                    || self.touches_known_inputs(
                        ctx,
                        tree,
                        (name, family),
                        index,
                        self.latest_listing(name).as_ref(),
                    )
            } else {
                self.may_hold_edited((name, family), changes.paths, roots)
            };
            if !may_run {
                run.unselectable.push(name.to_owned());
            }
            may_run
        });
    }

    /// Whether a check of `family` may be named after a file of `changed`, which forces it into
    /// the gate. Only the family's newest listing can say how it names its checks: with none,
    /// or with a name that starts like a path of the tree, a listing has to tell.
    ///
    /// A `nextest` family needs no listing for this: the adapter names each check after its test
    /// binary and test, never after a file. A new container keeps no listing, so its landings
    /// built the test binaries of such a held family only to read those names. On December 29,
    /// 2026 one landing spent 24 minutes on that build and ran none of the family's checks.
    fn may_hold_edited(
        &self,
        (name, family): (&str, &Family),
        changed: &[String],
        roots: &BTreeSet<&str>,
    ) -> bool {
        let Some(latest) = self.latest_listing(name) else {
            return family.adapter != Adapter::Nextest;
        };
        let changed = ignite_core::inputs::ChangedPaths::new(changed);
        latest.checks.iter().any(|listed| {
            let check = &listed.check;
            let name = check.as_str().split_once(':').map_or("", |(_, name)| name);
            let root = name.split('/').next().unwrap_or(name);
            plan::edited(check, &changed) || roots.contains(root)
        })
    }
}

impl CheckRun {
    /// What a gate's reply says of the families it did not list for want of a check it could run.
    pub(super) fn unselectable_line(&self) -> Option<(String, String)> {
        let count = self.unselectable.len();
        let word = if count == 1 { "family" } else { "families" };
        (count > 0).then(|| {
            (
                "left".to_owned(),
                format!(
                    "{count} {word} not listed, as no gate runs their checks for this change: {}",
                    self.unselectable.join(", ")
                ),
            )
        })
    }
}
