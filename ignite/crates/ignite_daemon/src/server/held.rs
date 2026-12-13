//! Restrict access to the original checkout during a gate.
use super::{Context, Exit, Reply, Request, Server, Verb, lock};
use ignite_core::ids::Handle;
impl Server {
    /// Two requests can both see a free tree before either registers.
    /// Check again with the handoff serialized until the handle exists.
    pub(super) fn admit_handle(
        &self,
        verb: &dyn Verb,
        ctx: &Context,
        req: &Request,
    ) -> Result<Handle, Reply> {
        let guard = (ctx.tree.is_some() && verb.waits_for_a_held_tree())
            .then(|| lock(&self.tree_admission));
        if guard.is_some() {
            if let Some(refused) = self.refuse_while_held(ctx, &req.verb) {
                return Err(refused);
            }
            // A stack changes branches. No test or command may still
            // be reading the previous checkout when the switch starts.
            if (req.verb == "land" && req.args.iter().any(|a| a == "--async")
                || matches!(req.verb.as_str(), "land" | "sync")
                    && self.leased_tree(ctx).is_some_and(|r| {
                        r.branch.as_deref().is_some_and(|b| b.starts_with("stack:"))
                    }))
                && let Some(tree) = ctx.tree.as_ref()
                && let Some((handle, running)) = self.handles.running_in(tree).first()
            {
                return Err(Reply::text(
                    Exit::Conflict,
                    format!("Wait for {running} {handle} before switching branches."),
                ));
            }
        }
        Ok(self.handles.create_for(
            &req.verb,
            ctx.session.as_ref(),
            ctx.tree.as_ref(),
            Some(req),
        ))
    }

    /// Refuses `verb` from a tree in which a verb that holds the tree, such as `land`, is
    /// still running. A daemon that restarted into a new release resumes a landing on its own,
    /// so the session that started it may not know it is still running; a second landing
    /// started beside it would rebase, build and push over the first.
    pub(super) fn refuse_while_held(&self, ctx: &Context, verb: &str) -> Option<Reply> {
        let tree = ctx.tree.as_ref()?;
        if matches!(verb, "test" | "run" | "check")
            && self.leased_tree(ctx).is_some_and(|r| {
                matches!(r.branch.as_deref(), Some("stack:paused" | "stack:starting"))
            })
        {
            return Some(Reply::text(
                Exit::Conflict,
                "The successor is paused. Commit local edits and run ignite sync before running more checks.",
            ));
        }
        let (handle, running) =
            self.handles
                .running_in(tree)
                .into_iter()
                .find(|(_, running)| {
                    self.registry
                        .get(running)
                        .is_some_and(|v| v.holds_the_tree())
                })?;
        if running == "land"
            && matches!(verb, "brief" | "test" | "run" | "check")
            && let Some(row) = self.leased_tree(ctx)
            && row.session.as_deref()
                == ctx
                    .session
                    .as_ref()
                    .map(ignite_core::ids::SessionId::as_str)
            && row.branch.as_deref() == Some("stack:running")
        {
            return None;
        }
        Some(Reply::text(
            Exit::Conflict,
            format!(
                "conflict {running} {handle} is still running in {tree}; `ignite {verb}` waits \
                 until it ends\n\
                 next     ignite wait {handle} (or ignite stop {handle} to end it)"
            ),
        ))
    }
}
