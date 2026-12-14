//! Run precisely the named checks in the requested build tree.
use super::{
    CheckName, CheckRun, Checks, Context, Error, IncompleteReason, Outcome, RunOptions, TreeId,
    incomplete,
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
        let (checks, mut tree) = match self.open_for(ctx, tree, options.stage) {
            Ok(opened) => opened,
            Err(error) => {
                for name in names {
                    run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
                }
                return run;
            }
        };
        let families: Vec<&str> = {
            let mut families: Vec<&str> = names.iter().map(CheckName::family).collect();
            families.sort_unstable();
            families.dedup();
            families
        };
        let only: std::collections::HashSet<CheckName> = names.iter().cloned().collect();
        // A stage-scoped listing samples a family, and a name asked for here may fall outside
        // the sample once the stage history has changed since the name was chosen. Naming the
        // checks as required makes the family list them, as `run_batches` does.
        tree.signals.required.extend(only.iter().cloned());
        let mut prepared =
            checks.prepare_only(ctx, &tree, &families, options, &mut run, Some(&only));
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
