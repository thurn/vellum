//! The emergency check of a landing, made when it starts, about once a minute while its gate
//! runs, and again once it holds the staging lease, just before it pushes (see
//! [`crate::emergency::refusing_landing`]).
//!
//! A landing refused at the push exits with code 6, as one refused at the start does, or with
//! code 4 when nobody could say whether an emergency is in force. Its gate
//! passed, and the checks it ran are in the result cache, so `ignite land` once the emergency
//! is over runs only what the commits landed meanwhile touch, and nothing when they touch
//! nothing.
//!
//! An emergency declared while the gate runs ends the gate at once (see [`super::watch`]). In
//! the week to 2026-12-17, 40 landings that the ticket comments say were paused at the push ran
//! about 60 core-hours of gate, most of it after the emergency had begun, and every one of them
//! was refused anyway. The checks that finished stay in the result cache, as they do at the push.
use std::fmt::Write as _;

use ignite_core::ids::{SessionId, TicketId};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::emergency::{Emergency, EmergencyHeard};
use ignite_core::tipround::shared::Command;

use super::env::TicketTree;
use super::{Landing, Stop, line};
use crate::emergency::PushCheck;
use crate::server::Context;

impl Landing {
    /// What the emergency check heard when no emergency refuses this landing, or `Err` with the
    /// refusal. `gated` says the gate has passed. `ignite_only` says whether the landing changes
    /// only Ignite's own source, which a landings-only emergency lets through (see
    /// [`crate::emergency::ignite_only`]); it is asked only during such an emergency.
    pub(super) fn refuse_if_frozen(
        &self,
        ctx: &Context,
        held: &TicketTree,
        session: &SessionId,
        ticket: &TicketId,
        gated: bool,
        ignite_only: &dyn Fn() -> bool,
    ) -> Result<EmergencyHeard, Stop> {
        let db = self.emergency_db.as_deref();
        let kept = gated.then_some(
            "the gate passed but nothing was pushed; its results are kept, so landing again runs \
             only what the commits landed meanwhile touch",
        );
        match crate::emergency::refusing_landing(ctx, db, &held.tree, session, ticket, ignite_only)
        {
            PushCheck::Clear(heard) => Ok(heard),
            PushCheck::Refused(emergency) => Err(refusal(ctx, session, &emergency, kept)),
            PushCheck::Unknown(error) => {
                let mut reply = Reply::text(
                    Exit::Unreachable,
                    "failed   the hub did not say whether an emergency is in force, and this \
                     machine has never heard from it, so the landing did not push",
                );
                let mut lines = vec![line("error", error)];
                lines.extend(kept.map(|kept| line("kept", kept)));
                lines.push(line("next", next_after_refusal(true, waits(ctx, session))));
                append(&mut reply, lines);
                Err(Box::new(reply))
            }
        }
    }

    /// The refusal that ends a running gate, when an emergency declared since the landing began
    /// refuses it (see [`super::watch`]). `None` while nothing refuses the landing, and also when
    /// nobody can say whether an emergency is in force: the check at the push then decides, so a
    /// hub that does not answer for a moment never ends a gate. `ignite_only` is as for
    /// [`Self::refuse_if_frozen`].
    pub(super) fn frozen_mid_gate(
        &self,
        ctx: &Context,
        held: &TicketTree,
        session: &SessionId,
        ticket: &TicketId,
        ignite_only: &dyn Fn() -> bool,
    ) -> Option<Stop> {
        let db = self.emergency_db.as_deref();
        match crate::emergency::refusing_landing(ctx, db, &held.tree, session, ticket, ignite_only)
        {
            PushCheck::Refused(emergency) => Some(refusal(
                ctx,
                session,
                &emergency,
                Some(
                    "the landing was ended when the emergency began; the checks that finished are \
                     kept, so landing again runs only the rest and what the commits landed \
                     meanwhile touch",
                ),
            )),
            PushCheck::Clear(_) | PushCheck::Unknown(_) => None,
        }
    }
}

/// The reply of a landing that an emergency in force refuses, with the `kept` line when the
/// landing ran checks whose results it keeps. Boxed, as every [`Stop`] is.
#[allow(clippy::unnecessary_box_returns)]
fn refusal(ctx: &Context, session: &SessionId, emergency: &Emergency, kept: Option<&str>) -> Stop {
    let mut reply = Reply::text(
        Exit::Paused,
        crate::emergency::paused_line(emergency, waits(ctx, session)),
    );
    let mut lines: Vec<_> = kept.map(|kept| line("kept", kept)).into_iter().collect();
    lines.push(line("next", next_after_refusal(false, waits(ctx, session))));
    append(&mut reply, lines);
    Box::new(reply)
}

fn append(reply: &mut Reply, lines: Vec<(String, String)>) {
    for (label, value) in lines {
        let _ = write!(reply.text, "\n{label:<8} {value}");
    }
}

/// Whether a refused landing may tell its caller to wait the emergency out. Neither a cloud
/// session nor a headless CLI worker (`cli-`) may (see [`crate::emergency::RELEASE_UNTIL_THAW`]).
///
/// A cloud session that waits out a freeze keeps one of the cloud's few session slots for as
/// long as the freeze lasts, which on 2026-12-10 was about 45% of the cloud's slot-hours. A CLI
/// worker's process ends with its turn, and `ignite wait emergency` with it: during one
/// landings freeze, four CLI workers that tried it ended their turns twice with saved work and
/// nothing woke them when the freeze ended. `ignite wait emergency` still works for both, for
/// an operator who tells a session to wait. An interactive session on a fleet machine outlives
/// the freeze, so it keeps both choices.
fn waits(ctx: &Context, session: &SessionId) -> bool {
    !super::publish::is_cloud(ctx) && !session.is_cli()
}

/// The `next` line of a refused landing. `unknown` says nobody could tell whether an emergency
/// is in force, and `wait` that the caller may wait the emergency out (see [`waits`]).
fn next_after_refusal(unknown: bool, wait: bool) -> &'static str {
    if unknown {
        "ignite land again once the hub answers"
    } else if wait {
        "ignite wait emergency, then ignite land; or ignite release, which keeps the branch \
         for a retry once the emergency ends"
    } else {
        crate::emergency::RELEASE_UNTIL_THAW
    }
}

impl Landing {
    /// Refuses the landing once the fetched `staging` tip commits a gate policy other than the
    /// one this daemon runs, because such a landing may not push. The landing asks before each
    /// replay, gate and turn at the lease, so none is spent on a refusal that is already certain,
    /// and [`Self::check_scope`] asks once more under the lease, just before the push. Each ask
    /// reads one committed file and fetches nothing.
    pub(super) fn refuse_if_policy_changed(ctx: &Context) -> Result<(), Stop> {
        if crate::manifests::candidate_policy_changed(ctx) {
            return Err(policy_changed());
        }
        Ok(())
    }

    /// The exact post-rebase paths are known and staging is leased. A
    /// repair ticket may change its own failing inputs. Other disjoint
    /// changes must remain landable, even when the incident has no owner.
    pub(super) fn check_scope(
        ctx: &Context,
        ticket: &TicketId,
        paths: &[String],
        lease: Option<&super::lease::HeldLease>,
    ) -> Result<(), Stop> {
        Self::refuse_if_policy_changed(ctx)?;
        if !ctx.config.revert_first() {
            return Ok(());
        }
        let io = |e| Box::new(crate::server::error_reply(&e));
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
                let stalled = now.seconds_since(issue.accepted_at) > 4.0 * 3600.0;
                let broken = issue
                    .build_broken_at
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
                    let reason = if broken && block.broken_build {
                        "the staging tip has failed to compile for more than 45 minutes"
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
        Ok(())
    }
}

/// The reply of a landing whose gate policy is obsolete.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn policy_changed() -> Stop {
    super::stop(
        Exit::Conflict,
        &[line(
            "held",
            "The candidate policy changed during the gate. Retry the landing.",
        )],
    )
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
