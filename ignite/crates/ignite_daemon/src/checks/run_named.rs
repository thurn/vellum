//! Run precisely the named checks in the requested build tree.
use std::collections::{BTreeMap, BTreeSet, HashSet};

use ignite_core::manifest::Kind;

use super::{
    CheckName, CheckRun, Checks, Context, Error, IncompleteReason, OpenTree, Outcome, RunOptions,
    TreeId, incomplete, named::group_scopes, prepare::on_threads,
};

impl Checks {
    /// What to list of each family that a replay runs only the checks in `names` of, and not the
    /// family as a whole (`whole`): their groups in a family with `list_groups`, their packages
    /// in a `nextest` family that can be listed for some packages. A family that cannot list part
    /// of itself has no entry, and neither has one with a check whose package is not known.
    ///
    /// A replay often runs one check of a family, which the gate left to it because the check
    /// fails at the gate's base too. It used to list the family whole to find that check, on
    /// every pass. For the recordings of a game's client that played every recording: 3 to 5
    /// minutes of listing on December 23, 2026 for a check that takes 2 seconds, so the recheck
    /// was too long for the landing's turn. For a game's Rust tests it built the tests of every
    /// package whose test names could have changed: 211 to 302 seconds in each of four passes of
    /// one landing on December 24, 2026, for a test whose own package needs none of the card
    /// crates that took most of that time.
    pub(crate) fn named_scopes(
        &self,
        tree: &OpenTree,
        names: &[CheckName],
        whole: &[&str],
    ) -> BTreeMap<String, Vec<String>> {
        let mut by_family = BTreeMap::<&str, Vec<&CheckName>>::new();
        for name in names {
            if !whole.contains(&name.family()) {
                by_family.entry(name.family()).or_default().push(name);
            }
        }
        let mut scopes = BTreeMap::new();
        for (family, checks) in by_family {
            let words: Vec<&str> = checks.iter().map(|check| check.as_str()).collect();
            scopes.extend(group_scopes(self, &words));
            if let Some(packages) = self.packages_holding(tree, family, &checks) {
                scopes.insert(family.to_owned(), packages);
            }
        }
        scopes
    }

    /// The packages of the tree that hold `names`, checks of a `nextest` family that can be listed
    /// for some packages, from the family's newest listing or from each check's `<package>::`
    /// prefix when the listing is missing or lacks that check. `None` when `names` is empty, a
    /// check names no package, or the tree lacks its package.
    pub(in crate::checks) fn packages_holding(
        &self,
        tree: &OpenTree,
        family: &str,
        names: &[&CheckName],
    ) -> Option<Vec<String>> {
        if names.is_empty() {
            return None;
        }
        let (_, declared) = self.families().find(|(name, _)| *name == family)?;
        if !Self::lists_packages(declared) {
            return None;
        }
        let listing = self.latest_listing(family);
        let packages: Option<BTreeSet<String>> = names
            .iter()
            .map(|name| {
                let package = listing
                    .as_ref()
                    .and_then(|kept| kept.checks.iter().find(|c| c.check == **name))
                    .and_then(|listed| listed.package.clone())
                    .or_else(|| nextest_package_of(name))?;
                let known = tree.graph.packages.iter().any(|p| p.name == package);
                known.then_some(package)
            })
            .collect();
        Some(packages?.into_iter().collect())
    }

    /// Calls `work` at once for each part of `families` that needs no compiled product another
    /// part needs, and returns what each call found, in the order of the families' first names.
    ///
    /// Listing a family can need a build, and no check runs until every family given to one
    /// [`Checks::prepare_scoped`] is listed. A replay used to give it all its families, so a
    /// `clippy` build, which its family is listed without, waited for the build that lists the
    /// Rust tests, and so did every check that needs no build. Families that share a product stay
    /// together, so that their packages are built in one command.
    pub(crate) fn apart<T: Send>(
        &self,
        families: &[&str],
        work: impl Fn(&[&str], &mut CheckRun) -> T + Sync,
    ) -> Vec<(T, CheckRun)> {
        let mut parts: Vec<(Vec<&str>, BTreeSet<&str>)> = Vec::new();
        for &name in families {
            let mut part = (vec![name], self.compiled_products(name));
            let (joined, apart) = parts
                .into_iter()
                .partition(|(_, products)| !products.is_disjoint(&part.1));
            parts = apart;
            for (names, products) in joined {
                part.0.extend(names);
                part.1.extend(products);
            }
            part.0.sort_unstable();
            parts.push(part);
        }
        parts.sort();
        on_threads(parts, |(names, _), own| work(&names, own))
    }

    /// The products that `family` needs to be listed or run and that take a build slot. An
    /// environment many families share, such as a Python one, is none.
    fn compiled_products(&self, family: &str) -> BTreeSet<&str> {
        let manifest = &self.settings.manifest;
        let Some(declared) = manifest.families.get(family) else {
            return BTreeSet::new();
        };
        let family = &declared.family;
        family
            .needs
            .iter()
            .chain(family.list_needs.iter().flatten())
            .filter(|name| {
                let product = manifest.products.get(*name);
                product.is_some_and(ignite_core::manifest::Product::uses_build_slot)
            })
            .map(String::as_str)
            .collect()
    }

    /// Runs the named checks in `tree`, reusing cached results unless `options.rerun`. A name
    /// its family does not list is incomplete.
    pub fn run(
        &self,
        ctx: &Context,
        tree: &TreeId,
        names: &[CheckName],
        options: &RunOptions,
    ) -> CheckRun {
        self.run_listed_at(ctx, tree, names, options, options.manifest_stage())
    }

    /// [`Checks::run`] with the commands `listing` resolves. A family whose commands name
    /// `{stage}` stores its results under the resolved command, so a run whose results another
    /// stage must find lists its checks as that stage does.
    pub(super) fn run_listed_at(
        &self,
        ctx: &Context,
        tree: &TreeId,
        names: &[CheckName],
        options: &RunOptions,
        listing: super::RunStage,
    ) -> CheckRun {
        self.run_named_at(ctx, tree, names, options, listing, false)
    }

    fn run_named_at(
        &self,
        ctx: &Context,
        tree: &TreeId,
        names: &[CheckName],
        options: &RunOptions,
        listing: super::RunStage,
        restrict_to_gate: bool,
    ) -> CheckRun {
        let mut run = CheckRun::default();
        let families = names.iter().map(CheckName::family).collect();
        let (checks, mut tree) = match self.open_scoped(ctx, tree, listing, Some(&families)) {
            Ok(opened) => opened,
            Err(error) => {
                for name in names {
                    run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
                }
                return run;
            }
        };
        let kept = restrict_to_gate
            .then(|| checks.names_in_gate_scope(ctx, &mut tree, names, &families, options))
            .flatten();
        let names = kept.as_deref().unwrap_or(names);
        if names.is_empty() {
            return run;
        }
        // A stage-scoped listing samples a family, and a name asked for here may fall outside
        // the sample once the stage history has changed since the name was chosen. Naming the
        // checks as required makes the family list them, as `run_batches` does.
        tree.signals.required.extend(names.iter().cloned());
        checks.run_named_in(ctx, &tree, names, options, &mut run, None);
        run
    }

    /// Lists the families of `names` in the open `tree`, then runs exactly those checks and adds
    /// what they found to `run`. No further command starts once `stop` is raised.
    pub(super) fn run_named_in(
        &self,
        ctx: &Context,
        tree: &super::OpenTree,
        names: &[CheckName],
        options: &RunOptions,
        run: &mut CheckRun,
        stop: Option<&std::sync::atomic::AtomicBool>,
    ) {
        let checks = self;
        let families: std::collections::HashSet<_> = names.iter().map(CheckName::family).collect();
        let only: std::collections::HashSet<CheckName> = names.iter().cloned().collect();
        // A repair or adaptation opens the train's inventory to prove exact names.
        // A change elsewhere in the inventory can invalidate its listing even when
        // all those checks still have cached passes. Ask only for their groups.
        let train_gate = options.stage == super::RunStage::Gate
            && tree.signals.stage() == super::RunStage::TipBefore;
        let test = options.stage == super::RunStage::Agent && options.verb == "test";
        let scopes = if train_gate || test {
            group_scopes(
                checks,
                &names.iter().map(CheckName::as_str).collect::<Vec<_>>(),
            )
        } else {
            checks.scopes_with(
                ctx,
                &std::collections::BTreeMap::new(),
                names.iter(),
                options,
            )
        };
        let among = checks
            .families()
            .filter(|(name, _)| families.contains(name))
            .collect::<Vec<_>>();
        let mut prepared =
            checks.prepare_families(ctx, tree, &among, options, run, None, &scopes, Some(&only));
        if tree.train_refused() {
            // A peer can refuse a train gate while this group is listing.
            // These checks still need a verdict on the next attempt.
            run.skipped += u32::try_from(names.len()).unwrap_or(u32::MAX);
            return;
        }
        for name in names {
            let listed = prepared.iter().any(|p| {
                p.keyed.iter().any(|k| k.listed.check == *name)
                    || p.broken.iter().any(|f| f.check == *name)
            });
            let family_failed = run
                .incomplete_families
                .iter()
                .any(|(f, _)| f == name.family());
            if !listed && !family_failed {
                let error = Error::NotFound(format!("{name} is not listed by its family"));
                let mut failure = incomplete(name, &error);
                failure.reason = Some(IncompleteReason::NotListed);
                run.finish(name, Outcome::Incomplete, Some(failure));
            }
        }
        for family in &mut prepared {
            family.keep(|check| names.contains(check), run);
        }
        checks.run_prepared_with_stop(ctx, tree, prepared, options, run, stop);
    }

    /// Judges only the held `checks` to restore and authoritatively lists only `retire_families`
    /// to confirm explicit check retirements, without listing, building or running unrelated
    /// families. Of a family it does not retire from, it lists only the groups or packages that
    /// hold `checks`, where the family can be listed so (see [`Checks::named_scopes`]). None of
    /// the listed checks runs when `obsolete` says that their results would be of no use.
    pub(crate) fn verify_held(
        &self,
        ctx: &Context,
        tree: &TreeId,
        checks: &[CheckName],
        retire_families: &[String],
        options: &RunOptions,
        obsolete: &dyn Fn(&[super::Prepared]) -> bool,
    ) -> CheckRun {
        let started = super::Stopwatch::start(ctx);
        let mut run = CheckRun::default();
        let families = checks
            .iter()
            .map(CheckName::family)
            .chain(retire_families.iter().map(String::as_str))
            .collect();
        let (runner, mut open) =
            match self.open_scoped(ctx, tree, super::RunStage::Gate, Some(&families)) {
                Ok(opened) => opened,
                Err(error) => {
                    run.incomplete_families
                        .push((format!("tree {tree}: {error}"), std::path::PathBuf::new()));
                    return run;
                }
            };
        run.declared_families.clone_from(&runner.settings.declared);
        let check_set: std::collections::HashSet<CheckName> = checks.iter().cloned().collect();
        open.signals.required.extend(check_set.iter().cloned());
        let retire_set: std::collections::HashSet<&str> =
            retire_families.iter().map(String::as_str).collect();
        let restore_families: std::collections::HashSet<&str> = checks
            .iter()
            .map(CheckName::family)
            .filter(|family| !retire_set.contains(family))
            .collect();
        let empty_scopes = BTreeMap::new();
        let retiring: Vec<&str> = retire_set.iter().copied().collect();
        let scopes = runner.named_scopes(&open, checks, &retiring);
        let mut prepared = Vec::new();
        if !retire_set.is_empty() {
            let among: Vec<_> = runner
                .families()
                .filter(|(name, _)| retire_set.contains(name))
                .collect();
            if !among.is_empty() {
                prepared.extend(runner.prepare_families(
                    ctx,
                    &open,
                    &among,
                    options,
                    &mut run,
                    None,
                    &empty_scopes,
                    None,
                ));
            }
        }
        if !restore_families.is_empty() {
            let among: Vec<_> = runner
                .families()
                .filter(|(name, _)| restore_families.contains(name))
                .collect();
            if !among.is_empty() {
                prepared.extend(runner.prepare_families(
                    ctx,
                    &open,
                    &among,
                    options,
                    &mut run,
                    None,
                    &scopes,
                    Some(&check_set),
                ));
            }
        }
        for family in &mut prepared {
            family.keep(|check| check_set.contains(check), &mut run);
        }
        prepared.retain(|family| !family.keyed.is_empty());
        if !prepared.is_empty() && !obsolete(&prepared) {
            runner.run_prepared(ctx, &open, prepared, options, &mut run);
        }
        let gate = started.ended("gate", ctx.clock.now());
        runner.record_gate(&open.id, options, &gate, &run);
        run
    }
}

impl Checks {
    /// [`Checks::run`] for a landing that reruns the checks its last gate failed before its
    /// full gate (see `crate::land::recheck_first`). A check whose family the gate's scope of
    /// the tree's change leaves out is left out here too, as the gate would not run it. When the
    /// change or the families cannot be read, every check runs, and the full gate after them
    /// reports the fault.
    pub fn run_in_scope(
        &self,
        ctx: &Context,
        tree: &TreeId,
        names: &[CheckName],
        options: &RunOptions,
    ) -> CheckRun {
        self.run_named_at(ctx, tree, names, options, super::RunStage::Gate, true)
    }

    /// Filters the named checks using the same open tree and manifest used to run them.
    fn names_in_gate_scope(
        &self,
        ctx: &Context,
        open: &mut OpenTree,
        names: &[CheckName],
        requested: &HashSet<&str>,
        options: &RunOptions,
    ) -> Option<Vec<CheckName>> {
        let worktree = super::verbs::worktree_changes(self, ctx, open).ok()?;
        let mut changes = super::scope::GateChanges::from(worktree.as_ref());
        let tracked = (!changes.deleted.is_empty()).then(|| open.tracked.clone());
        changes.remove_deleted_paths(open);
        let families: Vec<_> = self
            .families()
            .filter(|(name, f)| {
                requested.contains(name)
                    && f.kind == Kind::Regression
                    && !f.scheduled(&ctx.config)
                    && f.gate_admits(changes.paths)
            })
            .collect();
        let (among, _) = self.scope_with_deletions(ctx, open, &families, &mut changes);
        self.recheck_paths(ctx, open, &among, &changes, options);
        if let Some(tracked) = tracked {
            open.tracked = tracked;
        }
        let included: HashSet<_> = among.into_iter().map(|(name, _)| name).collect();
        Some(
            names
                .iter()
                .filter(|name| included.contains(name.family()))
                .cloned()
                .collect(),
        )
    }
}

/// The package name in a `nextest` check name (`<family>:<package>::<test>` or
/// `<family>:<package>::<target>::<test>`), or `None` for a check without `::`.
fn nextest_package_of(name: &CheckName) -> Option<String> {
    let (_, rest) = name.as_str().split_once(':')?;
    let (package, _) = rest.split_once("::")?;
    (!package.is_empty()).then(|| package.to_owned())
}
