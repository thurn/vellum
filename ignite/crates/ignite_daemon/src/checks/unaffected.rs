//! Checks the landing gate drops once their family is listed, because the change touches
//! nothing they read.
//!
//! The scope (`scope.rs`) leaves out a family whose inputs the change does not touch, but it
//! judges a `jsonl` family by its kept listing, so a family with none for the tree's inputs is
//! listed first. Any landing that changes a card gives several families a new listing hash, so
//! that is the usual case for a change based on a fresh tip. Until 2026-12-23 every check of
//! such a family was then planned: a landing that changed two documentation files built
//! `clippy` for 213 s and ran 1,692 checks, none of which read either file. They tested what
//! other landings had changed, which tip verification does.
//!
//! The change is judged by its own paths alone, never by what landed since its base. A check it
//! does not touch has the same inputs, and so the same result, as at the base, whether or not
//! that result is cached yet.
//!
//! A family in the always set stays whole unless it sets `builds`: some of its checks read
//! things their inputs do not name, such as the commit message, and they are cheap.
//!
//! A recent product catch does not keep a check here, as it does not keep its family in scope.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ignite_core::ids::{CheckName, Oid};
use ignite_core::inputs::{self, ChangedPaths};
use ignite_core::manifest::{Family, Kind};

use super::reach::Side;
use super::run_reads::RunReads;
use super::scope::GateChanges;
use super::{CheckRun, Checks, Keyed, OpenTree, Prepared, plan};
use crate::server::Context;

impl Checks {
    /// Removes from `prepared` each check that `changes` cannot affect, and each family left
    /// with no check, and names the checks in `run.unaffected`.
    pub(super) fn leave_unaffected(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        prepared: &mut Vec<Prepared>,
        changes: &GateChanges<'_>,
        run: &mut CheckRun,
    ) {
        let tracked: HashSet<&str> = tree.tracked.iter().map(String::as_str).collect();
        let mut side = Side::new(changes.paths, &tracked);
        side.unchanged = changes.unchanged.clone();
        let mut index = ChangedPaths::new(changes.paths);
        index.unchanged = changes.unchanged.clone();
        let deleted = ChangedPaths::new(changes.deleted);
        prepared.retain_mut(|listed| {
            let Some(declared) = self.settings.manifest.families.get(&listed.family) else {
                return true;
            };
            let family = &declared.family;
            if self.stays_whole(ctx, tree, &listed.family, family, changes, &index) {
                return true;
            }
            let named = family.touched_gate_inputs(changes.paths);
            let digests = family.digest_gate_patterns(changes.paths);
            let lost_inputs = self.checks_with_deleted_inputs(
                tree,
                family,
                listed.keyed.iter().map(|keyed| &keyed.listed),
                &deleted,
            );
            // Most of what checks read is in a part that their lists share, which is judged once.
            let mut shared = HashMap::new();
            let mut touched = |keyed: &Keyed| {
                matches!(keyed.reads, RunReads::Unknown { .. })
                    || *shared
                        .entry(Arc::as_ptr(keyed.inputs.shared()))
                        .or_insert_with(|| side.touches(paths_of(keyed.inputs.shared())))
                    || side.touches(paths_of(keyed.inputs.own()))
            };
            let before = listed.keyed.len();
            listed.keyed.retain(|keyed| {
                let check = &keyed.listed.check;
                let stays = touched(keyed)
                    || plan::edited(check, &index)
                    || named.iter().any(|prefix| check.as_str().starts_with(prefix))
                    || digests
                        .iter()
                        .any(|pattern| inputs::path_matches(pattern, check.as_str()))
                    || changes.deleted_input_checks.contains(check)
                    || lost_inputs.contains(check)
                    // The family does not say what this digest is computed from.
                    || (keyed.listed.digest.is_some()
                        && family.digest_inputs.is_empty()
                        && !family.machine_relative);
                if !stays {
                    run.unaffected.insert(check.clone());
                }
                stays
            });
            before == 0 || !listed.keyed.is_empty()
        });
    }

    /// Whether every check of the family stays: it is no regression family, it is in the always
    /// set and builds nothing, the ticket fixes a regression of it, or the change touches what
    /// decides which checks it lists or the digests they carry.
    fn stays_whole(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        changes: &GateChanges<'_>,
        index: &ChangedPaths,
    ) -> bool {
        family.kind != Kind::Regression
            || (family.always_for(changes.paths) && !family.builds)
            || changes.repairs(name)
            || self
                .manifest_file(ctx, name)
                .is_none_or(|file| index.any_matches(&file))
            || family
                .list_inputs
                .iter()
                .any(|path| index.any_matches(path))
            || inputs::touches(&family.digest_inputs, &tree.graph, index).unwrap_or(true)
    }
}

fn paths_of(inputs: &[(String, Oid)]) -> impl Iterator<Item = &str> {
    inputs.iter().map(|(path, _)| path.as_str())
}

impl CheckRun {
    /// The families of `scoped` the gate judged: those that still have a check in `prepared`,
    /// and those that listed none the change cannot affect. A family left with no check is not
    /// carried over to a later pass, and a replay has nothing of it to run again.
    pub(super) fn judged(&mut self, scoped: Vec<String>, prepared: &[Prepared]) -> Vec<String> {
        let unaffected: HashSet<&str> = self.unaffected.iter().map(CheckName::family).collect();
        let judged = |name: &String| {
            !unaffected.contains(name.as_str()) || prepared.iter().any(|p| p.family == *name)
        };
        self.touched_families.retain(judged);
        scoped.into_iter().filter(judged).collect()
    }
}
