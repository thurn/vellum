//! Reopened tickets must pass the checks which caused their revert. A
//! successful push can publish green only with builds of that exact SHA.

use super::args::LandArgs;
use super::by_verdict::Judged;
use super::env::{CheckVerdict, GateTree};
use super::lease::HeldLease;
use super::{Landing, Rebase, Rebased, Stop, TicketTree, conflict, line, stop};
use crate::checks::{GateRun, RunOptions};
use crate::claim::off_checks::Held;
use crate::server::{Context, error_reply};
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
            return Err(Box::new(error_reply(&e)));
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
            return Err(stop(
                Exit::CheckFailed,
                &[line(
                    "failed",
                    format!(
                        "{name} caused the revert and must pass before this ticket can land again"
                    ),
                )],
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

    /// The families declared `builds = true` that the verdict's gate judged, with `[land]
    /// recheck_builds`; none without it. A verdict once let a change that added an argument to
    /// a kernel function land over a commit that added a call with the old arguments in
    /// another crate: the gate had compiled only the change on its own base, and the replay
    /// onto the tip compiled nothing, so the tip stopped compiling until a tip round reverted
    /// the landing.
    pub(super) fn replay_builds(&self, ctx: &Context, judged: &Judged) -> Vec<String> {
        if !ctx.config.land.recheck_builds {
            return Vec::new();
        }
        let builds = self.gate.build_families();
        let deferred = judged.deferred_builds();
        let judged = match judged {
            Judged::Reused { families, .. } => families,
            Judged::Ran { gated, .. } => &gated.scoped,
        };
        judged
            .iter()
            .filter(|family| builds.contains_key(*family) && !deferred.contains(*family))
            .cloned()
            .collect()
    }

    /// The checks the hub has switched off that `ticket`'s regression holds, plus any explicit
    /// check retirements requested on `args` (see [`crate::claim::off_checks`]): none when a
    /// record on disk says the landing has already pushed, or may have.
    pub(super) fn off_checks(&self, ctx: &Context, ticket: &TicketId, args: &LandArgs) -> Held {
        if matches!(self.records.get(ticket), Ok(Some(_))) {
            return Held::default();
        }
        if args.allow_off && args.retire.is_empty() {
            return Held::default();
        }
        let (off, all_open) = crate::claim::off_checks::ticket_regressions(ctx, ticket);
        let checks = if args.allow_off { Vec::new() } else { off };
        Held::new(checks, all_open, args.retire.clone())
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

    pub(super) fn builds_passed(&self, ctx: &Context, gate: &GateRun) -> bool {
        let builds = self.gate.build_families();
        ctx.config.revert_first()
            && !gate
                .verified_builds(|name| builds.contains_key(name))
                .is_empty()
    }

    /// A gate only checks this ticket's paths. Another ticket may have
    /// changed a foreign build that has yet to pass on the staging branch.
    pub(super) fn green_parent(ctx: &Context, parent: &Commit) -> bool {
        ctx.config.revert_first()
            && ctx
                .config
                .repository
                .green
                .as_ref()
                .is_some_and(|branch| ctx.git.tip(branch).is_ok_and(|tip| tip == *parent))
    }

    /// Express commands only prove this release.
    pub(super) fn express_green(
        ctx: &Context,
        changed: &[String],
        run: &super::express::ExpressRun,
    ) -> bool {
        use crate::update::scope::{Source, checks_dir, ignite_change};
        let checks = checks_dir(&ctx.config);
        ctx.config.revert_first()
            && ctx.config.land.recheck_builds
            && run.passed()
            && (!run.ran.is_empty() || run.reused_after_s.is_some())
            && !run.carried
            && run.reused_on.is_none()
            && !changed.is_empty()
            && changed
                .iter()
                .all(|path| ignite_change(Source::ignite(&checks), path))
    }

    pub(super) fn publish_green(
        ctx: &Context,
        head: &Commit,
        lease: Option<&HeldLease>,
        built: bool,
    ) {
        if ctx.config.revert_first()
            && built
            && ctx.config.repository.green.is_some()
            && ctx
                .git
                .tip(&ctx.config.repository.staging)
                .is_ok_and(|at| &at == head)
            && !crate::manifests::candidate_policy_changed(ctx)
            && lease.is_some_and(HeldLease::confirmed)
        {
            crate::tip::green::move_green(ctx, head);
        }
    }
}
