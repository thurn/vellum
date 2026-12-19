//! Verify the current ticket checkout before touching it.
use super::{
    Context, Exit, Landing, Rebased, Reply, Stop, TicketTree, error_reply, line, render, short,
    stop,
};
impl Landing {
    pub(super) fn sync(&self, ctx: &Context, caller: Option<u32>, rebase: bool) -> Reply {
        let run = || -> Result<Reply, Stop> {
            if let Some(reply) = self.sync_stack(ctx, caller)? {
                return Ok(reply);
            }
            let held = self.held_tree(ctx, false)?;
            let (tip, onto) =
                crate::claim::staging_tip(ctx).map_err(|e| Box::new(error_reply(&e)))?;
            if !rebase
                && ctx.config.land.keep_base_on_sync
                && let Some(kept) = self.kept_base(ctx, &held, &tip)?
            {
                return Ok(kept);
            }
            Self::sync_onto(ctx, &held, &tip, &onto)
        };
        run().unwrap_or_else(|stop| *stop)
    }

    /// `[land] keep_base_on_sync`: a reply that keeps the branch's base, when the base is not
    /// the tip and no file the branch changes has changed on the tip since the base. Moving the
    /// base would only make the tree rebuild what the newer commits changed, and nothing about
    /// the branch's own files would differ. `ignite land` rebases onto the tip itself, so a kept
    /// base never reaches the integration branch. `None` when the sync must rebase.
    fn kept_base(
        &self,
        ctx: &Context,
        held: &TicketTree,
        tip: &super::Commit,
    ) -> Result<Option<Reply>, Stop> {
        let io = |e| Box::new(error_reply(&e));
        let branch_head = self.trees.head(&held.path).map_err(io)?;
        let base = ctx
            .git
            .merge_base(&held.path, &branch_head, tip)
            .map_err(io)?;
        if &base == tip {
            return Ok(None);
        }
        let mine = ctx.git.changed(&base, &branch_head).map_err(io)?;
        let theirs = ctx.git.changed(&base, tip).map_err(io)?;
        if mine.iter().any(|path| theirs.contains(path)) {
            return Ok(None);
        }
        let staging = &ctx.config.repository.staging;
        let lines = vec![
            line(
                "kept",
                format!(
                    "base {}: none of the branch's {} files changed on {staging} {} since",
                    short(&base),
                    mine.len(),
                    short(tip)
                ),
            ),
            line(
                "next",
                "ignite land rebases onto the tip; ignite sync --rebase moves it now",
            ),
        ];
        Ok(Some(Reply::text(Exit::Success, render(&lines))))
    }

    pub(super) fn sync_onto(
        ctx: &Context,
        held: &TicketTree,
        tip: &super::Commit,
        onto: &str,
    ) -> Result<Reply, Stop> {
        let lines = match Self::rebase(ctx, held, tip)? {
            Rebased {
                landed_since: 0, ..
            } => {
                vec![line("current", format!("already at {onto} {}", short(tip)))]
            }
            Rebased { landed_since, .. } => vec![line(
                "rebased",
                format!(
                    "onto {onto} {} ({landed_since} commits landed since)",
                    short(tip)
                ),
            )],
        };
        Ok(Reply::text(Exit::Success, render(&lines)))
    }

    /// Step 1: the ticket tree the request came from, held by the asking session and on its
    /// ticket's branch. With `whole`, no file in it may be neither committed nor ignored either;
    /// `ignite sync` leaves that to the rebase, which refuses only edits to tracked files.
    pub(super) fn held_tree(&self, ctx: &Context, whole: bool) -> Result<TicketTree, Stop> {
        let Some(tree) = &ctx.tree else {
            return Err(stop(Exit::Usage, &[line("failed", "not in a build tree")]));
        };
        let held = self
            .trees
            .ticket_tree(tree)
            .map_err(|e| Box::new(error_reply(&e)))?
            .ok_or_else(|| {
                stop(
                    Exit::Conflict,
                    &[line(
                        "conflict",
                        format!("{tree} is not leased to a ticket"),
                    )],
                )
            })?;
        if held.session.is_none() || held.session != ctx.session {
            let holder = held
                .session
                .as_ref()
                .map_or("no session".to_owned(), |s| format!("session {s}"));
            return Err(stop(
                Exit::Conflict,
                &[line(
                    "conflict",
                    format!("{} is held by {holder}, not this one", held.ticket),
                )],
            ));
        }
        let branch = self
            .trees
            .branch(&held.path)
            .map_err(|e| Box::new(error_reply(&e)))?;
        if let Some(wanted) = &held.branch
            && branch.as_ref() != Some(wanted)
        {
            let on = branch.map_or("a detached HEAD".to_owned(), |b| format!("branch {b}"));
            return Err(stop(
                Exit::Usage,
                &[
                    line("refused", format!("{} is on {on}", held.tree)),
                    line("next", format!("git switch {wanted}, then try again")),
                ],
            ));
        }
        if !whole {
            return Ok(held);
        }
        let stray = self
            .trees
            .uncommitted(&held.path)
            .map_err(|e| Box::new(error_reply(&e)))?;
        if !stray.is_empty() {
            let mut lines = vec![line(
                "refused",
                format!("{} files are neither committed nor ignored", stray.len()),
            )];
            lines.extend(stray.iter().take(10).map(|path| line("", path.clone())));
            if stray.len() > 10 {
                lines.push(line("", format!("and {} more", stray.len() - 10)));
            }
            lines.push(line(
                "next",
                "commit them, or move scratch output to your session's scratch folder",
            ));
            return Err(stop(Exit::Usage, &lines));
        }
        Ok(held)
    }
}
