//! Run precisely the named checks in the requested build tree.
use super::{
    CheckName, CheckRun, Checks, Context, Error, IncompleteReason, Outcome, RunOptions, TreeId,
    incomplete, named::group_scopes,
};

impl Checks {
    /// Runs the named checks in `tree`, reusing cached results unless `options.rerun`. A name
    /// its family does not list is incomplete.
    pub fn run(
        &self,
        ctx: &Context,
        tree: &TreeId,
        names: &[CheckName],
        options: &RunOptions,
    ) -> CheckRun {
        let mut run = CheckRun::default();
        let (checks, mut tree) = match self.open_for(ctx, tree, options.manifest_stage()) {
            Ok(opened) => opened,
            Err(error) => {
                for name in names {
                    run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
                }
                return run;
            }
        };
        let families: std::collections::HashSet<_> = names.iter().map(CheckName::family).collect();
        let only: std::collections::HashSet<CheckName> = names.iter().cloned().collect();
        // A stage-scoped listing samples a family, and a name asked for here may fall outside
        // the sample once the stage history has changed since the name was chosen. Naming the
        // checks as required makes the family list them, as `run_batches` does.
        tree.signals.required.extend(only.iter().cloned());
        let scopes = if options.stage == super::RunStage::Agent && options.verb == "test" {
            group_scopes(
                &checks,
                &names.iter().map(CheckName::as_str).collect::<Vec<_>>(),
            )
        } else {
            std::collections::BTreeMap::new()
        };
        let among = checks
            .families()
            .filter(|(name, _)| families.contains(name))
            .collect::<Vec<_>>();
        let mut prepared = checks.prepare_families(
            ctx,
            &tree,
            &among,
            options,
            &mut run,
            None,
            &scopes,
            Some(&only),
        );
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
            family.keep(|check| names.contains(check), &mut run);
        }
        checks.run_prepared(ctx, &tree, prepared, options, &mut run);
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
