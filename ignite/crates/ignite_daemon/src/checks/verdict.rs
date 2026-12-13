//! What `ignite check` stores when its gate passes: a verdict for the tree as it is (see
//! [`crate::verdicts`]).

use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{Verdict, VerdictKey};
use ignite_core::traits::{Error, Result};

use super::gate::GateRun;
use super::verbs::changed_paths;
use super::{Checks, OpenTree};
use crate::server::Context;
use crate::verdicts;

/// Stores a verdict for `tree` when `gated` passed with nothing incomplete, and returns the
/// reply line that says whether it was stored. A gate that did not pass stores nothing and
/// adds no line.
pub(super) fn store_lines(
    ctx: &Context,
    checks: &Checks,
    tree: &OpenTree,
    gated: &GateRun,
    before: Option<Result<VerdictKey>>,
) -> Vec<(String, String)> {
    if !gated.run.passed() {
        return Vec::new();
    }
    let line = match store(ctx, checks, tree, gated, before) {
        Ok(()) => "stored for this tree".to_owned(),
        Err(error) => format!("not stored: {error}"),
    };
    vec![("verdict".to_owned(), line)]
}

pub(super) fn snapshot(ctx: &Context, checks: &Checks, tree: &OpenTree) -> Result<VerdictKey> {
    let head = checks.trees.head(&tree.path)?;
    verdicts::key_for(ctx, &tree.path, &head)
}

fn store(
    ctx: &Context,
    checks: &Checks,
    tree: &OpenTree,
    gated: &GateRun,
    before: Option<Result<VerdictKey>>,
) -> Result<()> {
    let head = checks.trees.head(&tree.path)?;
    let key = verdicts::key_for(ctx, &tree.path, &head)?;
    if let Some(before) = before
        && before? != key
    {
        return Err(Error::Conflict(
            "the tree or its base changed during the gate".to_owned(),
        ));
    }
    store_keyed(ctx, checks, tree, gated, key, head)
}

/// Stores the verdict that `gated`, a gate that passed in `tree` at `head`, earned under `key`,
/// at the hub and in the local database. A landing calls it with the key it looked up.
pub(crate) fn store_keyed(
    ctx: &Context,
    checks: &Checks,
    tree: &OpenTree,
    gated: &GateRun,
    key: VerdictKey,
    head: Commit,
) -> ignite_core::traits::Result<()> {
    let verdict = Verdict {
        key,
        head,
        machine: ctx.machine.as_str().to_owned(),
        passed_at: ctx.clock.now(),
        families: gated.scoped.clone(),
        deferred_builds: gated.deferred_builds.clone(),
        verified_builds: if ctx.config.gate.zero_extra_builds {
            gated.verified_builds(|name| {
                checks
                    .settings
                    .manifest
                    .families
                    .get(name)
                    .is_some_and(|declared| declared.family.builds)
            })
        } else {
            Vec::new()
        },
        left_to_tip: u32::try_from(gated.left).unwrap_or(u32::MAX),
        displaced_catches: gated.displaced_catches.clone(),
        always_not_run: always_not_run(ctx, checks, tree, gated),
    };
    verdicts::remember(ctx, &checks.cache.conn(), &verdict)
}

impl GateRun {
    /// Scope includes families that were skipped or deferred. Preserve proof only
    /// when every scoped build family actually passed every selected check.
    pub(crate) fn verified_builds(&self, builds: impl Fn(&str) -> bool) -> Vec<String> {
        let mut verified = Vec::new();
        if !self.run.passed() || !self.deferred_builds.is_empty() {
            return verified;
        }
        for family in self.scoped.iter().filter(|name| builds(name)) {
            let mut results = self
                .run
                .outcomes
                .iter()
                .filter(|(name, _)| name.family() == family)
                .peekable();
            if results.peek().is_none()
                || !results.all(|(_, outcome)| *outcome == Outcome::Pass)
                || self
                    .known_failing
                    .iter()
                    .any(|(name, _)| name.family() == family)
                || self
                    .left_by_family
                    .get(family)
                    .is_some_and(|left| *left > 0)
                || self.run.cold_families.contains(family)
                || self.run.unlisted.contains(family)
                || self.run.unmeasured.contains(family)
                || self.deferred.contains(family)
                || self.carried.contains(family)
            {
                return Vec::new();
            }
            verified.push(family.clone());
        }
        verified
    }
}

/// The families in the gate's scope that are in the always set for this change but gave no
/// check an outcome, such as a family no machine here can run.
fn always_not_run(ctx: &Context, checks: &Checks, tree: &OpenTree, gated: &GateRun) -> Vec<String> {
    let changed = changed_paths(checks, ctx, tree).unwrap_or_default();
    let families = &checks.settings.manifest.families;
    gated
        .scoped
        .iter()
        .filter(|name| {
            families
                .get(name.as_str())
                .is_some_and(|declared| declared.family.always_for(&changed))
        })
        .filter(|name| {
            !gated
                .run
                .outcomes
                .iter()
                .any(|(check, _)| check.family() == name.as_str())
        })
        .cloned()
        .collect()
}

/// The verdict stored under `key`, at the hub or in the local database (see
/// [`verdicts::find`]).
pub(crate) fn find_keyed(ctx: &Context, checks: &Checks, key: &VerdictKey) -> Option<Verdict> {
    verdicts::find(ctx, &checks.cache.conn(), key)
}
