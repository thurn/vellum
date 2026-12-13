//! Restrict access to the original checkout during a gate.
use super::{Context, Exit, Reply, Server};
impl Server {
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
