//! A landing's read of the integration branch, and what it says when the remote refuses it or
//! gives no answer.

use super::{Commit, Context, Landing, Stop, error_reply, line, render, unanswered};

/// Where in a pass the landing reads the tip.
#[derive(Clone, Copy)]
pub(super) enum Stage {
    BeforeChecks,
    BeforePush,
    /// After a tip that conflicts with the change, or holds it, ended the landing's checks.
    Confirming,
}

impl Landing {
    /// The tip of the integration branch. A refused account is reported with the stage, what
    /// is kept and what to do. Returning the error drops the landing's lease.
    pub(super) fn staging_tip(ctx: &Context, stage: Stage) -> Result<Commit, Stop> {
        let staging = &ctx.config.repository.staging;
        ctx.git.tip(staging).map_err(|error| {
            let when = match stage {
                Stage::BeforeChecks => "before this pass ran any check",
                Stage::BeforePush => "after the checks, before the push",
                Stage::Confirming => "to confirm what ended the checks",
            };
            let stage = format!("reading {staging} {when}");
            if !error.access_refused() {
                return unanswered::remote_read(&error, &stage);
            }
            let mut reply = if super::publish::is_cloud(ctx) {
                crate::cloud_save::refused_fetch_reply(&error, &stage)
            } else {
                let mut reply = error_reply(&error);
                let next = "do not retry until an operator restores this account's access; keep \
                            the patch (git format-patch) if this checkout will not outlive you";
                let lines = [
                    line("at", &stage),
                    line(
                        "kept",
                        "this attempt pushed nothing, the landing holds no lease, and your \
                         commits stay on the ticket's branch",
                    ),
                    line("next", next),
                ];
                reply.text = format!("{}\n{}", reply.text, render(&lines));
                reply
            };
            unanswered::note_stage(&mut reply, &stage);
            Box::new(reply)
        })
    }
}
