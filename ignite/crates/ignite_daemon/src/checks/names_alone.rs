//! Which families a command lists by name alone (`list_names`).
//!
//! A family's `list` may play every check to print a digest of what it plays. The digests say
//! which checks an edit to the family's `digest_inputs` changed. They decide nothing when the
//! change also edits something every check hashes, since every check's key is new then. Vellum's
//! `card-scenarios` family spent about two minutes on them in each pass of each landing that
//! edited the engine.
//!
//! The choice depends only on the files the tree changes, so a landing's gate, its recheck of
//! one check, its replay and an `ignite test` in the same tree give a check the same key. Tip
//! verification always lists the digests: a later change to the `digest_inputs` alone finds the
//! results it stores.

use std::collections::BTreeMap;

use ignite_core::inputs::{self, ChangedPaths};
use ignite_core::manifest::Family;
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::RunStage;

use super::listings::Kept;
use super::scope::GateChanges;
use super::{Checks, OpenTree, RunOptions, verbs};
use crate::server::Context;

/// The name in the cache of a family's newest listing by name alone, which no family has.
fn reach_name(family: &str) -> String {
    format!(":reach:{family}")
}

impl Checks {
    /// Stores, on this machine only, a listing of every check of `family` by name, for
    /// [`Checks::may_read`] alone. It has no digests, so it must not become the family's newest
    /// listing. A cloud container starts with no listing, so without this one a family that its
    /// gate listed by name could read any file, and a landing that resolved a conflict in a file
    /// the family cannot read judged it again and built its program (270 to 955 CPU-seconds).
    pub(super) fn keep_for_reach(&self, family: &str, kept: &Kept) {
        if let Ok(text) = serde_json::to_string(kept) {
            self.cache
                .store_unkept_listing(&reach_name(family), &text);
        }
    }

    /// The listing that [`Checks::keep_for_reach`] stored.
    pub(super) fn reach_listing(&self, family: &str) -> Option<Kept> {
        self.latest_listing(&reach_name(family))
    }

    /// The families of `among` to list by name alone in `tree`, each as the family to list. A
    /// family whose changes cannot be read is left to its full listing.
    pub(super) fn listing_names(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        options: &RunOptions,
    ) -> BTreeMap<String, Family> {
        let declared: Vec<_> = among
            .iter()
            .filter_map(|&(name, family)| Some((name, family, family.listing_names()?)))
            .collect();
        // What tip verification or a release train's repair passes must be found under the keys
        // the next tip round asks for, which hold digests.
        let for_tip = options.class == Class::Tip
            || tree.train.is_some()
            || matches!(
                tree.signals.stage(),
                RunStage::TipBefore | RunStage::TipAfter
            );
        if declared.is_empty() || for_tip {
            return BTreeMap::new();
        }
        let Ok(changes) = verbs::worktree_changes(self, ctx, tree) else {
            return BTreeMap::new();
        };
        let changes = GateChanges::from(changes.as_ref());
        declared
            .into_iter()
            .filter(|(_, family, _)| self.every_key_is_new(tree, family, &changes))
            .map(|(name, _, names)| (name.to_owned(), names))
            .collect()
    }

    /// Whether `changes` edits something that every check of `family` hashes, whatever its
    /// digest. A deleted file of `digest_inputs` answers no: only the whole listing says which
    /// checks read it, and those must run.
    fn every_key_is_new(
        &self,
        tree: &OpenTree,
        family: &Family,
        changes: &GateChanges<'_>,
    ) -> bool {
        let digested = |paths: &[String]| {
            inputs::touched_with_locks(
                &family.digest_inputs,
                &tree.graph,
                paths,
                &changes.unchanged,
            )
        };
        let (Ok(edited), Ok(deleted)) = (digested(changes.paths), digested(changes.deleted)) else {
            return false;
        };
        if !deleted.is_empty() {
            return false;
        }
        let others: Vec<String> = (changes.paths.iter())
            .filter(|path| !edited.contains(path))
            .cloned()
            .collect();
        let mut index = ChangedPaths::new(&others);
        index.unchanged = changes.unchanged.clone();
        inputs::touches(&self.check_patterns(family, false), &tree.graph, &index).unwrap_or(false)
    }
}
