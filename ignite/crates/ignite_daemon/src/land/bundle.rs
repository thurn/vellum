//! Match the final commits to the original claim before the first push.
//! A rebase or formatter can change the count even if earlier tests passed.
use super::{
    Commit, Context, Exit, LandedWork, Landing, Stop, TicketTree, error_reply, line, stop,
};
use ignite_core::dispatch::{SliceMember, valid_bundle};

impl Landing {
    pub(super) fn bundle(
        &self,
        ctx: &Context,
        held: &TicketTree,
        base: &Commit,
        tip: &Commit,
        work: &mut LandedWork,
    ) -> Result<(), Stop> {
        let lease = self
            .trees
            .continuation(ctx.tree.as_ref().unwrap_or(&held.tree))
            .map_err(|e| Box::new(error_reply(&e)))?;
        if let Some(state) = &lease.stack {
            self.verify_stack(ctx, held, state)?;
        }
        if !lease.bundle {
            return Ok(());
        }
        let detail = ctx
            .hub
            .ticket(&held.ticket)
            .map_err(|e| Box::new(error_reply(&e)))?;
        if detail.bundle.is_empty() {
            return Err(stop(
                Exit::Conflict,
                &[line(
                    "refused",
                    "The hub cannot confirm the current bundle membership.",
                )],
            ));
        }
        let commits = self
            .trees
            .commit_paths(&held.path, base, tip)
            .map_err(|e| Box::new(error_reply(&e)))?;
        let actual = detail
            .bundle
            .iter()
            .zip(&commits)
            .map(|(member, commit)| SliceMember {
                ticket: member.ticket.clone(),
                files: commit.paths.clone(),
            })
            .collect::<Vec<_>>();
        if detail.ticket.session != held.session
            || detail.ticket.tree.as_ref() != ctx.tree.as_ref()
            || detail.ticket.machine.as_ref() != Some(&ctx.machine)
            || !commits.iter().map(|c| &c.commit).eq(&work.commits)
            || !valid_bundle(&detail.bundle, &actual, &work.commits, &work.files)
        {
            return Err(stop(
                Exit::Conflict,
                &[line(
                    "refused",
                    "A bundle needs one clean commit per task in the order in its brief, touching only the named files.",
                )],
            ));
        }
        work.bundle = actual;
        Ok(())
    }
}
