//! Run precisely the named checks in the requested build tree.
use super::{
    CheckName, CheckRun, Checks, Context, Error, IncompleteReason, Outcome, RunOptions, TreeId,
    incomplete, named::group_scopes,
};

impl Checks {
    /// The groups to list of each family that a replay runs only the checks in `names` of, and
    /// not the family as a whole (`whole`). A family that cannot list part of itself
    /// (`list_groups`) has none.
    ///
    /// A replay often runs one check of a family, which the gate left to it because the check
    /// fails at the gate's base too. It used to list the family whole to find that check, on
    /// every pass. For the recordings of a game's client that played every recording: 3 to 5
    /// minutes of listing on December 23, 2026 for a check that takes 2 seconds, so the recheck
    /// was too long for the landing's turn.
    pub(crate) fn named_groups(
        &self,
        names: &[CheckName],
        whole: &[&str],
    ) -> std::collections::BTreeMap<String, Vec<String>> {
        let mut words = std::collections::BTreeMap::<&str, Vec<&str>>::new();
        for name in names {
            if !whole.contains(&name.family()) {
                words.entry(name.family()).or_default().push(name.as_str());
            }
        }
        let mut groups = std::collections::BTreeMap::new();
        for words in words.values() {
            groups.extend(group_scopes(self, words));
        }
        groups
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
        let mut run = CheckRun::default();
        let (checks, mut tree) = match self.open_for(ctx, tree, listing) {
            Ok(opened) => opened,
            Err(error) => {
                for name in names {
                    run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
                }
                return run;
            }
        };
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
        let scopes = if options.stage == super::RunStage::Agent && options.verb == "test" {
            group_scopes(
                checks,
                &names.iter().map(CheckName::as_str).collect::<Vec<_>>(),
            )
        } else {
            checks.scopes_with(ctx, &std::collections::BTreeMap::new(), names.iter())
        };
        let among = checks
            .families()
            .filter(|(name, _)| families.contains(name))
            .collect::<Vec<_>>();
        let mut prepared =
            checks.prepare_families(ctx, tree, &among, options, run, None, &scopes, Some(&only));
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
    /// families.
    pub fn verify_held(
        &self,
        ctx: &Context,
        tree: &TreeId,
        checks: &[CheckName],
        retire_families: &[String],
        options: &RunOptions,
    ) -> CheckRun {
        let started = super::Stopwatch::start(ctx);
        let mut run = CheckRun::default();
        let (runner, mut open) = match self.open_for(ctx, tree, super::RunStage::Gate) {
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
        let empty_scopes = std::collections::BTreeMap::new();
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
                    &empty_scopes,
                    Some(&check_set),
                ));
            }
        }
        for family in &mut prepared {
            family.keep(|check| check_set.contains(check), &mut run);
        }
        prepared.retain(|family| !family.keyed.is_empty());
        if !prepared.is_empty() {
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
        let scoped = self.scoped_families(ctx, tree);
        let kept: Vec<CheckName> = names
            .iter()
            .filter(|name| {
                scoped
                    .as_ref()
                    .is_none_or(|families| families.iter().any(|f| f == name.family()))
            })
            .cloned()
            .collect();
        if kept.is_empty() {
            return CheckRun::default();
        }
        self.run(ctx, tree, &kept, options)
    }

    /// The families the gate's scope of the change in `tree` holds, found as the gate finds
    /// them; `None` when they cannot be read.
    fn scoped_families(&self, ctx: &Context, tree: &TreeId) -> Option<Vec<String>> {
        use ignite_core::manifest::Kind;
        let (checks, mut open) = self.open_for(ctx, tree, super::RunStage::Gate).ok()?;
        let worktree = super::verbs::worktree_changes(&checks, ctx, &open).ok()?;
        let mut changes = super::scope::GateChanges::from(&worktree);
        changes.remove_deleted_paths(&mut open);
        let families: Vec<_> = checks
            .families()
            .filter(|(_, f)| {
                f.kind == Kind::Regression
                    && !f.scheduled(&ctx.config)
                    && f.gate_admits(changes.paths)
            })
            .collect();
        let (among, _) = checks.scope_with_deletions(ctx, &open, &families, &mut changes);
        Some(among.iter().map(|(name, _)| (*name).to_owned()).collect())
    }
}
