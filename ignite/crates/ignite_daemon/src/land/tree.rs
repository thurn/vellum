//! Verify the current ticket checkout before touching it.
use super::{
    Context, Exit, Landing, Rebased, Reply, Stop, TicketTree, error_reply, line, render, short,
    stop,
};
impl Landing {
    pub(super) fn sync(&self, ctx: &Context, caller: Option<u32>) -> Reply {
        let run = || -> Result<Reply, Stop> {
            if let Some(reply) = self.sync_stack(ctx, caller)? {
                return Ok(reply);
            }
            let held = self.held_tree(ctx, false)?;
            let (tip, onto) =
                crate::claim::green_or_tip(ctx).map_err(|e| Box::new(error_reply(&e)))?;
            Self::sync_onto(ctx, &held, &tip, &onto)
        };
        run().unwrap_or_else(|stop| *stop)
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
