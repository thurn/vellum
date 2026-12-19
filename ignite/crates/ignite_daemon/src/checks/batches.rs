//! Running one family's checks in batches from one listing, for tip verification.
//!
//! [`Checks::run`] lists and keys the whole family each time it is called. A tip round runs a
//! family in batches, each about a minute of recorded cost, so that machines can share the
//! work, and listing a family of thousands of checks once per batch cost most of a round's
//! time. Here the tree is opened and the family listed and keyed once, and each batch runs from
//! that listing.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

use ignite_core::ids::{CheckName, InputHash, TreeId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::traits::Error;

use super::{CheckRun, Checks, Prepared, RunOptions, incomplete};
use crate::server::Context;

/// A check that passed and the input hash it passed at.
pub type Pass = (CheckName, InputHash);

pub struct BatchCallbacks<'a> {
    /// Claims a batch immediately before it runs.
    pub claim: &'a dyn Fn(u32) -> bool,
    /// Receives the exact result keys of failures after each batch.
    pub failed: &'a dyn Fn(&[ResultKey]),
    /// Receives each check that passed in a batch, with the input hash it passed at, after the
    /// batch, so a train round can post its passes before it ends.
    pub passed: &'a dyn Fn(&[Pass]),
    /// When raised (for example because a sibling family failed a required check), skips new
    /// builds and check runs in this family as well.
    pub stop: Option<&'a AtomicBool>,
}

impl Checks {
    /// Each family's `covered_by` from the manifest: the family whose checks find every fault
    /// its checks find. Tip verification runs only the covering family's check of a name both
    /// families list.
    pub(crate) fn covered_by(&self) -> &BTreeMap<String, String> {
        &self.settings.manifest.covered_by
    }

    /// The families declared `single_batch = true`, whose `run` command checks the whole
    /// family regardless of `{checks}` and therefore runs in one tip batch.
    pub(crate) fn single_batch(&self) -> BTreeSet<String> {
        self.settings
            .manifest
            .families
            .iter()
            .filter(|(_, declared)| declared.family.single_batch)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Each family's `tip_claim_seconds`, for the families that declare one.
    pub(crate) fn tip_claim_seconds(&self) -> BTreeMap<String, f64> {
        self.settings
            .manifest
            .families
            .iter()
            .filter_map(|(name, declared)| {
                Some((name.clone(), f64::from(declared.family.tip_claim_seconds?)))
            })
            .collect()
    }

    /// Runs `batches` of the family `family` in `tree`, listing and keying the family once.
    /// `claim` is asked right before each batch, with the batch's number, and a batch it
    /// refuses is skipped. Returns the run and how many batches ran.
    pub(crate) fn run_batches(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        options: &RunOptions,
        callbacks: &BatchCallbacks<'_>,
    ) -> (CheckRun, usize) {
        let mut run = CheckRun::default();
        let (checks, mut tree) = match self.open_for(ctx, tree, options.manifest_stage()) {
            Ok(opened) => opened,
            Err(error) => {
                for name in batches.iter().flat_map(|(_, names)| names) {
                    run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
                }
                return (run, 0);
            }
        };
        if callbacks
            .stop
            .is_some_and(|stop| stop.load(Ordering::SeqCst))
        {
            return (run, 0);
        }
        let only: HashSet<CheckName> = batches
            .iter()
            .flat_map(|(_, names)| names.iter().cloned())
            .collect();
        // A selected witness still has to be listed when history changes
        // between discovery and running a batch.
        tree.signals.required.extend(only.iter().cloned());
        let prepared = checks.prepare_only(ctx, &tree, &[family], options, &mut run, Some(&only));
        let family_failed = run.incomplete_families.iter().any(|(f, _)| f == family);
        let keyed_by_name: HashMap<&CheckName, usize> = prepared
            .first()
            .map(|p| {
                p.keyed
                    .iter()
                    .enumerate()
                    .map(|(i, k)| (&k.listed.check, i))
                    .collect()
            })
            .unwrap_or_default();
        let broken_by_name: HashMap<&CheckName, usize> = prepared
            .first()
            .map(|p| {
                p.broken
                    .iter()
                    .enumerate()
                    .map(|(i, f)| (&f.check, i))
                    .collect()
            })
            .unwrap_or_default();
        let mut ran = 0;
        for (batch, names) in batches {
            if callbacks
                .stop
                .is_some_and(|stop| stop.load(Ordering::SeqCst))
            {
                break;
            }
            if !(callbacks.claim)(*batch) {
                continue;
            }
            ran += 1;
            if family_failed {
                // The listing failed every try; the family's failure stands for its checks.
                continue;
            }
            let mut keyed = Vec::new();
            let mut broken = Vec::new();
            for name in names {
                if let Some(&i) = keyed_by_name.get(name) {
                    keyed.push(prepared[0].keyed[i].clone());
                } else if let Some(&i) = broken_by_name.get(name) {
                    let failure = prepared[0].broken[i].clone();
                    run.finish(&failure.check, Outcome::Incomplete, Some(failure.clone()));
                    broken.push(failure);
                } else {
                    let error = Error::NotFound(format!("{name} is not listed by its family"));
                    run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
                }
            }
            let wanted = if prepared.is_empty() {
                Vec::new()
            } else {
                vec![Prepared {
                    family: family.to_owned(),
                    keyed,
                    broken,
                }]
            };
            let previous_failures = run.failed_keys.len();
            let previous_outcomes = run.outcomes.len();
            checks.run_prepared_with_stop(ctx, &tree, wanted, options, &mut run, callbacks.stop);
            (callbacks.failed)(&run.failed_keys[previous_failures..]);
            (callbacks.passed)(&passes(&run, previous_outcomes));
        }
        (run, ran)
    }
}

/// The checks that passed in `run` from its `from`th outcome on, with their verified hashes.
fn passes(run: &CheckRun, from: usize) -> Vec<Pass> {
    run.outcomes[from..]
        .iter()
        .filter(|(_, outcome)| *outcome == Outcome::Pass)
        .filter_map(|(check, _)| Some((check.clone(), run.input_hashes.get(check)?.clone())))
        .collect()
}
