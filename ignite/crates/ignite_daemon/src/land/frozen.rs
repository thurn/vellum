//! The emergency check of a landing, made when it starts and again once it holds the staging
//! lease, just before it pushes (see [`crate::emergency::refusing_landing`]).
//!
//! A landing refused at the push exits with code 6, as one refused at the start does, or with
//! code 4 when nobody could say whether an emergency is in force. Its gate
//! passed, and the checks it ran are in the result cache, so `ignite land` once the emergency
//! is over runs only what the commits landed meanwhile touch, and nothing when they touch
//! nothing.

use std::fmt::Write as _;

use ignite_core::ids::{SessionId, TicketId};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::emergency::EmergencyHeard;
use ignite_core::tipround::shared::Command;

use super::env::TicketTree;
use super::{Landing, Stop, line};
use crate::emergency::PushCheck;
use crate::server::Context;

impl Landing {
    /// What the emergency check heard when no emergency refuses this landing, or `Err` with the
    /// refusal. `gated` says the gate has passed.
    pub(super) fn refuse_if_frozen(
        &self,
        ctx: &Context,
        held: &TicketTree,
        session: &SessionId,
        ticket: &TicketId,
        gated: bool,
    ) -> Result<EmergencyHeard, Stop> {
        let db = self.emergency_db.as_deref();
        let mut lines = Vec::new();
        let mut reply =
            match crate::emergency::refusing_landing(ctx, db, &held.tree, session, ticket) {
                PushCheck::Clear(heard) => return Ok(heard),
                PushCheck::Refused(emergency) => crate::emergency::refusal_reply(&emergency),
                PushCheck::Unknown(error) => {
                    lines.push(line("error", error));
                    Reply::text(
                        Exit::Unreachable,
                        "failed   the hub did not say whether an emergency is in force, and \
                         this machine has never heard from it, so the landing did not push",
                    )
                }
            };
        let unknown = reply.exit == Exit::Unreachable;
        if gated {
            lines.push(line(
                "kept",
                "the gate passed but nothing was pushed; its results are kept, so landing \
                 again runs only what the commits landed meanwhile touch",
            ));
        }
        lines.push(line(
            "next",
            next_after_refusal(unknown, super::publish::is_cloud(ctx)),
        ));
        for (label, value) in lines {
            let _ = write!(reply.text, "\n{label:<8} {value}");
        }
        Err(Box::new(reply))
    }
}

/// The `next` line of a refused landing. `unknown` says nobody could tell whether an emergency
/// is in force, and `cloud` that this is a cloud session's daemon.
///
/// A cloud session that waits out a freeze keeps one of the cloud's few session slots for as
/// long as the freeze lasts, which on 2026-12-10 was about 45% of the cloud's slot-hours. A
/// release with `--hold-until freeze` loses nothing: the hub keeps the saved branch, holds the
/// ticket from every worker until the freeze ends, and gives the slot to another ticket. So a
/// cloud session is told only to release. `ignite wait emergency` still works there, for an
/// operator who tells a session to wait. On a fleet machine a waiting worker costs one of many,
/// so it keeps both choices.
fn next_after_refusal(unknown: bool, cloud: bool) -> &'static str {
    if unknown {
        "ignite land again once the hub answers"
    } else if cloud {
        "ignite release --hold-until freeze -m \"<note>\"; the hub keeps the branch and \
         returns the ticket to the pool when the freeze ends, and landing again then runs only \
         what the commits landed meanwhile touch"
    } else {
        "ignite wait emergency, then ignite land; or ignite release, which keeps the branch \
         for a retry once the emergency ends"
    }
}

impl Landing {
    /// The exact post-rebase paths are known and staging is leased. A
    /// repair ticket may change its own failing inputs. Other disjoint
    /// changes must remain landable, even when the incident has no owner.
    pub(super) fn check_scope(
        ctx: &Context,
        ticket: &TicketId,
        paths: &[String],
        lease: Option<&super::lease::HeldLease>,
    ) -> Result<bool, Stop> {
        if crate::manifests::candidate_policy_changed(ctx) {
            return Err(super::stop(
                Exit::Conflict,
                &[line(
                    "held",
                    "The candidate policy changed during the gate. Retry the landing.",
                )],
            ));
        }
        if !ctx.config.revert_first() {
            return Ok(false);
        }
        let io = |e| Box::new(crate::server::error_reply(&e));
        let mut can_publish = !super::publish::is_cloud(ctx);
        // Train blockers have their own leases and repair owners. A stale
        // candidate incident cannot constrain staging paths in train mode.
        let issue = if ctx.config.effective_train().is_some() {
            None
        } else {
            ctx.hub
                .candidate_round(&Command::Recovery)
                .map_err(io)?
                .recovery
        };
        if let Some(issue) = issue {
            let now = ctx.clock.now();
            let master = ctx.git.tip(&ctx.config.repository.master).map_err(io)?;
            if !ctx.git.is_ancestor(&issue.oldest, &master).map_err(io)? {
                // A portable gate cannot establish that another platform's
                // failure has cleared. Only the verifier can close that gap.
                can_publish &= issue.broken_commit.is_none()
                    && !issue.obstacles.iter().any(|block| block.broken_green);
                let stalled = now.seconds_since(issue.accepted_at) > 4.0 * 3600.0;
                let broken = issue
                    .green_broken_at
                    .is_some_and(|at| now.seconds_since(at) > 45.0 * 60.0);
                for block in &issue.obstacles {
                    if issue.ticket.as_deref() == Some(ticket.as_str())
                        || block.repair.as_deref() == Some(ticket.as_str())
                    {
                        continue;
                    }
                    let Some(input) = block.inputs.iter().find(|input| overlaps(paths, input))
                    else {
                        continue;
                    };
                    let reason = if broken
                        && block.broken_green
                        && let Some(branch) = &ctx.config.repository.green
                        && Some(ctx.git.tip(branch).map_err(io)?) == issue.broken_commit
                    {
                        "green has failed to compile for more than 45 minutes"
                    } else if stalled && block.repair.is_some() {
                        "a regression has held master for more than four hours"
                    } else {
                        continue;
                    };
                    let repair = block
                        .repair
                        .as_deref()
                        .or(issue.ticket.as_deref())
                        .map_or_else(String::new, |id| format!(" The repair is {id}."));
                    return Err(super::stop(
                        Exit::Conflict,
                        &[
                            line(
                                "held",
                                format!(
                                    "{reason}. {} reads {input}, which this landing changes.{repair}",
                                    block.check
                                ),
                            ),
                            line(
                                "next",
                                "Land disjoint paths or retry once the affected checks pass.",
                            ),
                        ],
                    ));
                }
            }
        }
        if !lease.is_some_and(super::lease::HeldLease::confirmed) {
            return Err(super::stop(
                Exit::Conflict,
                &[line(
                    "held",
                    "the hub did not confirm the staging lease after the scoped check",
                )],
            ));
        }
        Ok(can_publish)
    }
}

fn overlaps(paths: &[String], input: &str) -> bool {
    let input = input.trim_end_matches('/');
    !matches!(input, "" | ".")
        && paths.iter().any(|p| {
            p == input
                || p.strip_prefix(input)
                    .is_some_and(|suffix| suffix.starts_with('/'))
        })
}
