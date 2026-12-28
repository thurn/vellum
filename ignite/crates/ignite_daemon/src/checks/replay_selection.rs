//! Families of which a replay runs no check, found without listing them.
//!
//! A replay lists each family whose checks the change names for it (`gate_inputs_run_on_replay`)
//! and then keeps the checks whose inputs the commits landed since the gate touch
//! ([`crate::land::both_sides::Sides::narrow`]). Listing a family can need a program built at the
//! replayed commit. When commits had landed that touch only other checks of the family, such as
//! another card's file, the replay built that program and then ran nothing with it.
//!
//! So the replay first asks the family's newest listing, which is usually the one its own gate
//! made. That listing names the same checks with the same inputs as a new one would when all of
//! these hold, and otherwise the family is listed as before:
//!
//! - The checks' own files at the gated commit hash as they did when the listing was made, so it
//!   saw the change as the gate judged it.
//! - Neither side deletes a file, or edits a lock file, a file that every check of the family
//!   reads or one that its commands, its listing or its programs are made from. The files that
//!   `digest_inputs` names are the exception, since they decide a check's digest and not which
//!   checks there are.
//! - Each landed file that lies among the checks' files is an input that a listed check names. A
//!   file that no check names may add one.

use std::collections::HashSet;

use ignite_core::inputs::{self, ChangedPaths, UnchangedLocks, is_lock};
use ignite_core::manifest::{Adapter, Family, InputPattern};

use super::listings::{Kept, Listing, Origin};
use super::{Checks, OpenTree, Prepared, RunOptions};
use crate::land::both_sides::Sides;
use crate::server::Context;

impl Checks {
    /// The checks of the family `name` keyed at the replayed commit in `tree`, from the family's
    /// newest listing, when that listing holds for a replay with these `sides`.
    pub(crate) fn replay_listing(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        sides: &Sides,
    ) -> Option<Prepared> {
        let family = &self.settings.manifest.families.get(name)?.family;
        let samples = family.stage_history
            || family.machine_relative
            || !family.gate_list_paths.is_empty()
            || tree.gate_paths.get(name).is_some();
        let sources_unknown = ctx.config.gate.zero_extra_builds && family.list_inputs_complete;
        if family.adapter != Adapter::Jsonl
            || samples
            || sources_unknown
            || self.may_list_otherwise(ctx, tree, (name, family), sides)
        {
            return None;
        }
        let kept = self.latest_listing(name)?;
        if kept.checks.is_empty()
            || may_add_check(tree, family, &kept, &sides.landed)
            || !Self::made_at_gate(ctx, tree, family, &kept, sides)
        {
            return None;
        }
        let listing = Listing {
            partial: false,
            checks: kept.checks,
            origin: Origin::Made { key: None },
            reads: kept.reads,
        };
        let (keyed, broken, _) = self.key_listing(ctx, tree, (name, family), &listing, None);
        broken.is_empty().then(|| Prepared {
            family: name.to_owned(),
            keyed,
            broken,
        })
    }

    /// Records the products that `name` would have built to be listed for a replay that runs
    /// none of its checks.
    pub(crate) fn record_unselected_replay(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        options: &RunOptions,
    ) {
        if let Some(declared) = self.settings.manifest.families.get(name) {
            let family = &declared.family;
            let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
            self.record_skipped_builds(ctx, tree, name, needs, options);
        }
    }

    /// Whether an edit of either side may change which checks the family lists, or the inputs
    /// they name, in a way that the checks' own files do not show.
    fn may_list_otherwise(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        sides: &Sides,
    ) -> bool {
        let tracked: HashSet<&str> = tree.tracked.iter().map(String::as_str).collect();
        let edited: Vec<String> = sides.change.iter().chain(&sides.landed).cloned().collect();
        if edited
            .iter()
            .any(|path| !tracked.contains(path.as_str()) || is_lock(path))
        {
            return true;
        }
        let none = UnchangedLocks::default();
        let Ok(digested) =
            inputs::touched_with_locks(&family.digest_inputs, &tree.graph, &edited, &none)
        else {
            return true;
        };
        let index = ChangedPaths::new(&edited);
        if self
            .command_files(ctx, name)
            .iter()
            .any(|file| index.any_matches(file))
        {
            return true;
        }
        let others: Vec<String> = edited
            .into_iter()
            .filter(|path| !digested.contains(path))
            .collect();
        let mut made_from = self.declared_patterns(ctx, tree, name, family);
        made_from.extend(family.list_inputs.iter().cloned().map(InputPattern::Path));
        inputs::touches(&made_from, &tree.graph, &ChangedPaths::new(&others)).unwrap_or(true)
    }

    /// Whether the listed checks' own files were, when the listing was made, what they are at the
    /// commit the landing's gate passed on.
    fn made_at_gate(
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        kept: &Kept,
        sides: &Sides,
    ) -> bool {
        let Some(gated) = &sides.gated else {
            return false;
        };
        let paths = Self::listed_source_paths(ctx, tree, &tree.graph, family, &kept.checks);
        let Ok(mut ids) = inputs::object_ids_at(ctx.git.as_ref(), &tree.path, &paths, gated) else {
            return false;
        };
        ids.sort();
        if family.listing_ignores_comments {
            ids = Self::listing_ids_at(ctx, tree, &tree.tracked, ids, gated, &sides.landed);
        }
        Self::sources_hash(&ids) == kept.sources
    }
}

/// Whether one of the `landed` files lies where the family's checks have their files and is none
/// that a listed check names, so that a new listing may hold a check that `kept` lacks.
fn may_add_check(tree: &OpenTree, family: &Family, kept: &Kept, landed: &[String]) -> bool {
    let named: HashSet<&str> = kept
        .checks
        .iter()
        .flat_map(|check| check.inputs.iter().map(String::as_str))
        .collect();
    let unnamed: Vec<String> = landed
        .iter()
        .filter(|path| !named.contains(path.as_str()))
        .cloned()
        .collect();
    let among = Checks::source_patterns(tree, family, &kept.checks);
    inputs::touches(&among, &tree.graph, &ChangedPaths::new(&unnamed)).unwrap_or(true)
}
