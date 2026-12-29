//! A landing's read of the integration branch, and what it says when the remote refuses it.

use super::{Commit, Context, Landing, Stop, error_reply, line, render};

/// Where in a pass the landing reads the tip.
#[derive(Clone, Copy)]
pub(super) enum Stage {
    BeforeChecks,
    BeforePush,
}

impl Landing {
    /// The tip of the integration branch. A refused account is reported with the stage, what
    /// is kept and what to do. Returning the error drops the landing's lease.
    pub(super) fn staging_tip(ctx: &Context, stage: Stage) -> Result<Commit, Stop> {
        let staging = &ctx.config.repository.staging;
        ctx.git.tip(staging).map_err(|error| {
            let mut reply = error_reply(&error);
            if error.access_refused() {
                let when = match stage {
                    Stage::BeforeChecks => "before this pass ran any check",
                    Stage::BeforePush => "after the checks, before the push",
                };
                let stage = format!("reading {staging} {when}");
                if super::publish::is_cloud(ctx) {
                    return Box::new(crate::cloud_save::refused_fetch_reply(&error, &stage));
                }
                let next = "do not retry until an operator restores this account's access; keep \
                            the patch (git format-patch) if this checkout will not outlive you";
                let lines = [
                    line("at", stage),
                    line(
                        "kept",
                        "this attempt pushed nothing, the landing holds no lease, and your \
                         commits stay on the ticket's branch",
                    ),
                    line("next", next),
                ];
                reply.text = format!("{}\n{}", reply.text, render(&lines));
            }
            Box::new(reply)
        })
    }
}
