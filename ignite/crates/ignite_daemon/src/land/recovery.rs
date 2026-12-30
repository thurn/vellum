//! Reopened tickets must pass the checks which caused their revert.

use std::collections::BTreeSet;

use super::args::LandArgs;
use super::both_sides::Sides;
use super::by_verdict::Judged;
use super::env::{CheckVerdict, GateTree};
use super::replies::{is_conflict, refused_by, stopped};
use super::{Landing, Rebase, Rebased, Stop, TicketTree, conflict, line, short, stop, unanswered};
use crate::checks::{GateRun, RunOptions};
use crate::claim::off_checks::Held;
use crate::server::{Context, error_reply};
use crate::steps;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::Landed;
use ignite_core::protocol::reverted::Mark;
use ignite_core::protocol::{Outcome, client::Exit, tickets::REVERTED_KEY};

pub(super) fn checked_repairs(ctx: &Context, ticket: &TicketId) -> Result<Vec<CheckName>, Stop> {
    if ctx.config.revert_first() || ctx.config.effective_train().is_some() {
        Ok(repairs(ctx, ticket)?.1)
    } else {
        Ok(Vec::new())
    }
}

pub(super) fn repairs(ctx: &Context, ticket: &TicketId) -> Result<(bool, Vec<CheckName>), Stop> {
    let detail = match ctx.hub.ticket(ticket) {
        Ok(d) => d,
        Err(e) if ctx.config.revert_first() || ctx.config.effective_train().is_some() => {
            return Err(unanswered::read(
                &e,
                "reading the ticket for checks it must repair",
            ));
        }
        Err(_) => return Ok((false, Vec::new())),
    };
    let Some(reverted) = detail.ticket.metadata.get(REVERTED_KEY) else {
        return Ok((false, Vec::new()));
    };
    if !ctx.config.revert_first() && ctx.config.effective_train().is_none() {
        return Ok((true, Vec::new()));
    }
    let checks = reverted
        .get("checks")
        .and_then(|v| serde_json::from_value::<Vec<CheckName>>(v.clone()).ok())
        .filter(|names| !names.is_empty())
        .ok_or_else(|| {
            stop(
                Exit::Conflict,
                &[line(
                    "refused",
                    format!("the reverted ticket {ticket} has no valid list of failing checks"),
                )],
            )
        })?;
    Ok((true, checks))
}

/// For a ticket a tip round reverted, whether the landing from `onto` to `head` holds the
/// reverted work again (see [`ignite_core::protocol::reverted`]); `None` for any other ticket.
/// The hub closes a reverted ticket only when this is `Some(true)`, so a landing of only the
/// fix leaves it open. A failure to tell counts as not restored and is printed.
pub(super) fn restores_revert(
    ctx: &Context,
    ticket: &TicketId,
    onto: &Commit,
    head: &Commit,
) -> Option<bool> {
    let detail = ctx.hub.ticket(ticket).ok()?;
    let mark = Mark::of(&detail.ticket.metadata)?;
    match mark.restored_by(ctx.git.as_ref(), onto, head) {
        Ok(restored) => Some(restored),
        Err(error) => {
            eprintln!(
                "ignite: could not tell whether {ticket} restores {}: {error}",
                mark.revert
            );
            Some(false)
        }
    }
}

/// The note on a landing's reply when the landing did not apply its ticket's reverted work
/// again, so the hub kept the ticket open; `None` otherwise.
pub(super) fn unrestored_note(ctx: &Context, landed: &Landed) -> Option<String> {
    if landed.restores_revert != Some(false) {
        return None;
    }
    let ticket = &landed.ticket;
    let mark = ctx
        .hub
        .ticket(ticket)
        .ok()
        .and_then(|detail| Mark::of(&detail.ticket.metadata));
    let restore = mark.as_ref().map_or_else(
        || "the command on the reverted line of `ignite brief`".to_owned(),
        |mark| format!("`{}`", mark.restore_command()),
    );
    Some(format!(
        "{ticket} stays open: this landing does not apply its reverted work again, so the work \
         is still missing from the tip. Apply it with {restore}, keep the fix, and land again."
    ))
}

pub(super) fn require_passes(names: &[CheckName], results: &[CheckVerdict]) -> Result<(), Stop> {
    for name in names {
        if !results
            .iter()
            .any(|r| r.check == *name && r.outcome == Outcome::Pass && !r.build_failed)
        {
            return Err(refused_by(
                &[line(
                    "failed",
                    format!(
                        "{name} caused the revert and must pass before this ticket can land again"
                    ),
                )],
                std::slice::from_ref(name),
            ));
        }
    }
    Ok(())
}

impl Judged {
    pub(super) fn displaced_catches(&self) -> &[CheckName] {
        match self {
            Self::Reused {
                displaced_catches, ..
            } => displaced_catches,
            Self::Ran { gated, .. } => &gated.displaced_catches,
        }
    }

    /// The base the change was judged on: `base`, the branch's base now, unless a reused verdict
    /// was earned on an earlier base before the branch was rebased.
    pub(super) fn gated_on<'a>(&'a self, base: &'a Commit) -> &'a Commit {
        match self {
            Self::Reused { on: Some(on), .. } => on,
            _ => base,
        }
    }

    pub(super) fn deferred_builds(&self) -> &[String] {
        match self {
            Self::Reused {
                deferred_builds, ..
            } => deferred_builds,
            Self::Ran { gated, .. } => &gated.deferred_builds,
        }
    }
}

impl Landing {
    /// Step 2: rebases the ticket's branch onto `tip`.
    pub(super) fn rebase(ctx: &Context, held: &TicketTree, tip: &Commit) -> Result<Rebased, Stop> {
        match ctx.git.rebase_onto(&held.path, tip) {
            Ok(Rebase::Clean {
                onto,
                head,
                landed_since,
            }) => Ok(Rebased {
                onto,
                head,
                landed_since,
            }),
            Ok(Rebase::Conflict { files }) => Err(conflict(ctx, tip, &files)),
            Err(error) => Err(Box::new(error_reply(&error))),
        }
    }

    /// [`Self::rebase`] for a landing, whose `tip` was read some time ago. After a conflict it
    /// reads `staging` again, and rebases onto the newest tip when there is a newer one. So the
    /// reply never names a tip that `staging` has left, and a conflict that is gone does not end
    /// the landing. The caller goes on from the result's `onto`, not from `tip`.
    pub(super) fn rebase_onto_newest(
        ctx: &Context,
        held: &TicketTree,
        tip: &Commit,
    ) -> Result<Rebased, Stop> {
        let staging = &ctx.config.repository.staging;
        let mut tip = tip.clone();
        loop {
            let refused = match Self::rebase(ctx, held, &tip) {
                Err(reply) if is_conflict(&reply) => reply,
                done => return done,
            };
            if steps::stop_requested() {
                return Err(stopped());
            }
            // The conflict already found says more than a failed read.
            tip = match ctx.git.tip(staging) {
                Ok(newest) if newest != tip => newest,
                _ => return Err(refused),
            };
            Self::refuse_if_policy_changed(ctx)?;
            steps::step(format!("rebasing onto {staging} {}", short(&tip)));
        }
    }

    /// The families the verdict's gate judged that a replay runs again: with `[land]
    /// recheck_builds`, those declared `builds = true`, otherwise those of them that `[land]
    /// recheck_shared_packages` names, and whatever these settings say, those with checks that
    /// the change to `changed` names for its replay. A verdict once let a change that added an
    /// argument to a kernel function land over a commit that added a call with the old arguments
    /// in another crate: the gate had compiled only the change on its own base, and the replay
    /// onto the tip compiled nothing, so the tip stopped compiling until a tip round reverted
    /// the landing.
    pub(super) fn replay_families(
        &self,
        ctx: &Context,
        judged: &Judged,
        changed: &[String],
    ) -> Vec<String> {
        let mut again: BTreeSet<String> = BTreeSet::new();
        if ctx.config.land.recheck_builds {
            again.extend(self.gate.build_families().into_keys());
        } else {
            again.extend(self.shared_package_families(ctx));
        }
        again.extend(self.gate.replayed_gate_families(changed));
        let deferred = judged.deferred_builds();
        let judged = match judged {
            Judged::Reused { families, .. } => families,
            Judged::Ran { gated, .. } => &gated.scoped,
        };
        judged
            .iter()
            .filter(|family| again.contains(*family) && !deferred.contains(*family))
            .cloned()
            .collect()
    }

    /// `families`, with those of `[land.merge_additions] lint` when the replay `merged` any.
    pub(super) fn with_lint(ctx: &Context, families: &[String], merged: bool) -> Vec<String> {
        let mut all = families.to_vec();
        if let Some(rule) = ctx.config.land.merge_additions.as_ref().filter(|_| merged) {
            let missing = rule.lint.iter().filter(|family| !families.contains(family));
            all.extend(missing.cloned());
        }
        all
    }

    /// The `builds = true` families that `[land] recheck_shared_packages` names.
    fn shared_package_families(&self, ctx: &Context) -> Vec<String> {
        let named = &ctx.config.land.recheck_shared_packages;
        if named.is_empty() {
            return Vec::new();
        }
        let builds = self.gate.build_families();
        named
            .iter()
            .filter(|family| builds.contains_key(*family))
            .cloned()
            .collect()
    }

    /// Of `families`, those that the replay `replayed` onto `onto` runs again, with what each
    /// side of it edits. None do when the replay is onto the gated base. The families of
    /// `recheck_shared_packages` are left out when no package holds edits of both sides, before
    /// the landing waits for a tree to list them in.
    pub(super) fn replayed_builds(
        &self,
        ctx: &Context,
        families: &[String],
        gated_on: &Commit,
        at: &Rebased,
        (onto, replayed): (&Commit, &Commit),
    ) -> ignite_core::traits::Result<(Vec<String>, Sides)> {
        if families.is_empty() || gated_on == onto {
            return Ok((Vec::new(), Sides::default()));
        }
        let mut sides = Sides {
            change: ctx.git.changed(onto, replayed)?,
            landed: ctx.git.changed(gated_on, onto)?,
            ..Sides::default()
        };
        let mut families = families.to_vec();
        if !ctx.config.land.recheck_builds {
            let shared = self.shared_package_families(ctx);
            if families.iter().any(|family| shared.contains(family))
                && !sides.share_a_package(ctx.git.as_ref(), replayed)
            {
                families.retain(|family| !shared.contains(family));
            }
        }
        if families.is_empty() {
            return Ok((families, Sides::default()));
        }
        let gated = (*gated_on == at.onto).then_some(&at.head);
        sides.compare_locks(ctx.git.as_ref(), onto, gated, replayed);
        Ok((families, sides))
    }

    /// Read ownership after resolving any previous push, so even a retry that
    /// needs a new gate must account for all the ticket's held checks.
    pub(super) fn off_checks(
        ctx: &Context,
        ticket: &TicketId,
        args: &LandArgs,
    ) -> Result<Held, Stop> {
        if args.allow_off && args.retire.is_empty() {
            return Ok(Held::default());
        }
        let (off, all_open) = crate::claim::off_checks::ticket_regressions(ctx, ticket)
            .map_err(|e| unanswered::read(&e, "reading the regression checks the ticket holds"))?;
        let checks = if args.allow_off { Vec::new() } else { off };
        Ok(Held::new(checks, all_open, args.retire.clone()))
    }

    pub(super) fn require_repairs(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        checks: &[CheckName],
        gated: &GateRun,
    ) -> Result<(), Stop> {
        let missing: Vec<_> = checks
            .iter()
            .filter(|name| {
                !gated
                    .run
                    .outcomes
                    .iter()
                    .any(|(n, o)| n == *name && *o == Outcome::Pass)
            })
            .cloned()
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        let fresh = RunOptions {
            rerun: true,
            ..options.clone()
        };
        let results = self.gate.run_checks(ctx, tree, &missing, &fresh);
        require_passes(&missing, &results)
    }
}
