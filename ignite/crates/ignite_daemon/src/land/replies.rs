//! The replies of a landing that are built from its results alone: a landed one's, a failed
//! gate's, and the session title of a landed ticket.

use super::lint_names::lint_names;
use std::path::Path;

use serde_json::json;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::LandRefusal;

use super::express::ExpressRun;
use super::format::Formatted;
use super::records::LandingRecord;
use super::timeline::Timeline;
use super::verification::{FLEET_CHECKS, hold_next, questions};
use super::{Landing, Rebased, Stop, line, short, stop};
use crate::checks::verbs::{built_lines, gate_lines, render};
use crate::checks::{Failure, GateRun, UnfiledRegression};
use crate::server::Context;

const RETRY_REGRESSION_FILING: &str = "run `ignite land` again to retry filing the staging regressions. \
            If filing fails again, `ignite release` with a note naming the checks, the tip \
            commit and the hub error. See `ignite guide blocked`";

pub(super) fn retry_regression_filing<'a>(
    mut problems: impl Iterator<Item = &'a UnfiledRegression>,
) -> &'static str {
    if problems.any(|problem| matches!(problem, UnfiledRegression::Verification { .. })) {
        "run `ignite land` again after the fleet verification listed above. If it is still \
         pending, `ignite release` with the verification ticket in the note"
    } else {
        RETRY_REGRESSION_FILING
    }
}

/// The `next` line of a refused landing. When the hub could not file a regression, another
/// landing attempt retries the write. The worker fixes any failures that passed at the base
/// before retrying.
fn refused_next(gated: &GateRun, recheck_on_retry: bool) -> String {
    if not_started(gated) {
        "a build could not start because the machine failed, not because of your change: \
         land again; if it repeats, `ignite release` with a note naming the build and its \
         record; see `ignite guide blocked`"
            .to_owned()
    } else if let Some(blocker) = only_verification(gated) {
        hold_next(blocker)
    } else if gated.not_compared {
        super::evidence::NEXT.to_owned()
    } else if !gated.fleet_only.is_empty() && gated.passes_at_base.is_empty() {
        fleet_only_next()
    } else if !gated.unfiled_regressions.is_empty() {
        let retry = retry_regression_filing(gated.unfiled_regressions.values());
        if gated.passes_at_base.is_empty() {
            retry.to_owned()
        } else {
            let checks = gated
                .passes_at_base
                .iter()
                .map(CheckName::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            format!("fix {checks} in your tree, then {retry}")
        }
    } else if tip_unknown(gated) {
        "run the failing check once with `ignite test <check>`; if it passes, land again, \
         otherwise `ignite release` with a note naming the check, the tip commit and the first \
         lines of its output; see `ignite guide blocked`"
            .to_owned()
    } else if recheck_on_retry {
        "the failure is yours, even if it looks unrelated: fix it in your tree and commit before \
         running `ignite land` again. Keep your current base. Landing checks the recorded failures \
         first. If you cannot fix them, `ignite release` with a note naming the checks and why"
            .to_owned()
    } else {
        "the failure is yours, even if it looks unrelated: fix it in your tree, commit \
         and land again without a rebase, because the landing replays your commits onto the tip \
         itself and a rebase makes the tree build again; nothing landed; see `ignite guide blocked`"
            .to_owned()
    }
}

/// The `next` line of a cloud landing refused only by checks that fail in its container at
/// the tip as well, which a fleet machine passed there. Fixing them in the container is
/// impossible and landing without them would leave them unjudged, so the ticket goes to the
/// fleet, whose gate runs them.
pub(super) fn fleet_only_next() -> String {
    format!(
        "ignite release --needs {} -m \"<note>\"; the checks above fail in this container even \
         without your change and pass on the fleet, so a fleet machine must land it",
        ignite_core::hub_commands::HUB_CAPABILITY
    )
}

/// Whether a build could not start because the machine failed.
fn not_started(gated: &GateRun) -> bool {
    gated.run.build_failures.iter().any(|(_, output)| {
        std::fs::read_to_string(output)
            .is_ok_and(|text| text.starts_with(crate::build::NOT_STARTED))
    })
}

/// Whether the failures could not be compared with the tip.
fn tip_unknown(gated: &GateRun) -> bool {
    gated
        .base
        .as_deref()
        .is_some_and(|base| base.starts_with("not compared with the tip"))
}

/// Whether a refused gate's failures are the change's own: the reply that says "the failure is
/// yours" (see [`refused_next`]), and not a machine fault, a staging regression or a failure
/// whose result at the tip is unknown.
pub(super) fn failure_is_yours(gated: &GateRun) -> bool {
    !not_started(gated)
        && only_verification(gated).is_none()
        && gated.unfiled_regressions.is_empty()
        && gated.fleet_only.is_empty()
        && !tip_unknown(gated)
}

/// The verification ticket of a gate refused only by checks that fail on staging too and wait
/// for the fleet to verify that failure: no build failed, no failure passes at the base, and
/// every failing check has a verification ticket. Several tickets name the first; the next
/// worker meets any other one still open and holds the ticket again.
///
/// The landing waits for the answer itself (see [`super::verification`]). This reply is for one
/// that got none in time. Telling its worker to land again made it release the ticket, which the
/// pool handed straight back out: in December 2026 three cloud sessions in 15 minutes each
/// claimed a ticket blocked this way and ran the landing gate into the same staging failure.
fn only_verification(gated: &GateRun) -> Option<&TicketId> {
    if !gated.run.build_failures.is_empty()
        || !gated.passes_at_base.is_empty()
        || gated.run.failures.is_empty()
    {
        return None;
    }
    let mut blockers = gated.run.failures.iter().map(|failure| {
        match gated.unfiled_regressions.get(&failure.check) {
            Some(UnfiledRegression::Verification { ticket, .. }) => Some(ticket),
            _ => None,
        }
    });
    let first = blockers.next()??;
    blockers.all(|blocker| blocker.is_some()).then_some(first)
}

/// The reply to a gate that failed: exit code 2, the failures with paths relative to the
/// repository, and instructions for resolving the failures.
pub(super) fn failed_gate(
    staging: &str,
    rebased: &Rebased,
    gated: &GateRun,
    gate_path: &Path,
    recheck_on_retry: bool,
) -> Reply {
    let mut lines = vec![line(
        "rebased",
        format!("onto {staging} {}", short(&rebased.onto)),
    )];
    lines.extend(built_lines(&gated.run));
    lines.extend(gate_lines(gated));
    if !recheck_on_retry && gated.unfiled_regressions.is_empty() {
        let rerun = crate::checks::verbs::rerun_command(&gated.run)
            .unwrap_or_else(|| "ignite check".to_owned());
        lines.push(line("rerun", rerun));
    }
    let next = refused_next(gated, recheck_on_retry);
    lines.push(line("next", &next));
    let prefix = format!("{}/", gate_path.display());
    let text = render(&lines).replace(&prefix, "");
    let waits = only_verification(gated).and_then(|_| {
        let failures = gated.run.failures.iter();
        questions(failures.map(|f| gated.unfiled_regressions.get(&f.check)))
    });
    Reply {
        exit: Exit::CheckFailed,
        text,
        json: Some(json!({
            (FLEET_CHECKS): waits.unwrap_or_default(),
            "failures": gated.run.failures.iter().map(|f| json!({
                "check": f.check, "outcome": f.outcome, "at": f.at, "message": f.message,
            })).collect::<Vec<_>>(),
            "base": gated.base,
            "next": next,
            (REFUSED_FOR): refused_for(gated),
        })),
        handle: None,
    }
}

/// The key of the failed checks ([`LandRefusal`]) in the JSON of a refused landing's reply.
pub(super) const REFUSED_FOR: &str = "refused_for";

/// The checks that failed `gated` and the products that did not build. When there are neither,
/// the checks and families that gave no verdict.
fn refused_for(gated: &GateRun) -> LandRefusal {
    let run = &gated.run;
    let failed = |failure: &&Failure| failure.outcome == Outcome::Fail;
    let named = |failure: &Failure| failure.check.to_string();
    let mut checks: Vec<String> = run.failures.iter().filter(failed).map(named).collect();
    checks.extend(
        run.build_failures
            .iter()
            .map(|(product, _)| product.clone()),
    );
    if checks.is_empty() {
        checks.extend(run.failures.iter().map(named));
        checks.extend(run.incomplete_families.iter().map(|(name, _)| name.clone()));
    }
    let at_base = gated.unfiled_regressions.keys().chain(&gated.fleet_only);
    let said = run
        .failures
        .iter()
        .filter_map(|failure| failure.message.as_deref());
    // A product that did not build says why in its log.
    let logs: Vec<String> = run
        .build_failures
        .iter()
        .filter_map(|(_, log)| std::fs::read_to_string(log).ok())
        .collect();
    LandRefusal {
        lints: lint_names(said.chain(logs.iter().map(String::as_str))),
        checks,
        fails_at_base: at_base.map(ToString::to_string).collect(),
        ..LandRefusal::default()
    }
}

/// The reply of a landing refused with `lines` because of `checks`.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn refused_by(lines: &[(String, String)], checks: &[CheckName]) -> Stop {
    let mut reply = stop(Exit::CheckFailed, lines);
    let refusal = LandRefusal {
        checks: checks.iter().map(ToString::to_string).collect(),
        ..LandRefusal::default()
    };
    reply.json = Some(json!({ "text": reply.text, REFUSED_FOR: refusal }));
    reply
}

/// The key in the JSON of the reply of a landing that [`gave_up`].
pub(super) const TIP_MOVED: &str = "tip_moved";

/// The reply, with `lines`, of a landing that gave up because its tip kept moving.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn gave_up(lines: &[(String, String)]) -> Stop {
    let mut reply = stop(Exit::Conflict, lines);
    reply.json = Some(json!({ "text": reply.text, TIP_MOVED: true }));
    reply
}

/// The reply of a landing that stopped because someone asked it to (see `crate::stop`); the
/// server replaces it with the stopped reply.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn stopped() -> Stop {
    stop(
        Exit::Conflict,
        &[line("stopped", "the landing was stopped")],
    )
}

/// The reply of a landing whose commits `staging` already holds, so nothing is left to push.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn nothing_to_land(staging: &str) -> Stop {
    stop(
        Exit::Usage,
        &[
            line(
                "failed",
                format!("nothing to land: {staging} holds every commit"),
            ),
            line("next", "ignite close -m \"<reason>\" closes the ticket"),
        ],
    )
}

/// The reply to a rebase onto `tip` that conflicts in `files`, in the ticket tree or in the
/// object database: exit code 3, the first ten files, and how to resolve them.
/// The fetch comes first because the worker may read the reply after `staging` has moved again.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn conflict(ctx: &Context, tip: &Commit, files: &[String]) -> Stop {
    let repository = &ctx.config.repository;
    let mut lines = vec![line(
        "conflict",
        format!(
            "rebasing onto {} {} conflicts in {} files",
            repository.staging,
            short(tip),
            files.len()
        ),
    )];
    lines.extend(files.iter().take(10).map(|f| line("", f.clone())));
    lines.push(line(
        "next",
        format!(
            "git fetch {} {}, git rebase {}, resolve them, git rebase --continue, \
             then ignite land at once",
            repository.remote,
            fetched_as(&repository.remote, &repository.staging),
            ignite_core::refname::tracking_name(&repository.remote, &repository.staging)
        ),
    ));
    lines.push(line(
        "",
        "run no tests or lint first (the gate does); if you rewrote logic, run only its test",
    ));
    let mut reply = stop(Exit::Conflict, &lines);
    reply.json = Some(json!({ "text": reply.text, REBASE_CONFLICT: files }));
    reply
}

/// What `git fetch <remote>` needs to update the tracking ref of `name`: the name of a branch, or
/// the whole refspec of a custom ref, which git's default refspec leaves out.
fn fetched_as(remote: &str, name: &str) -> String {
    use ignite_core::refname::{is_branch, remote_ref, tracking_ref};
    if is_branch(name) {
        name.to_owned()
    } else {
        format!("+{}:{}", remote_ref(name), tracking_ref(remote, name))
    }
}

/// The key of the conflicting files in the JSON of a landing's reply to a rebase conflict.
pub(super) const REBASE_CONFLICT: &str = "rebase_conflict";

/// Whether `reply` is that of [`conflict`].
pub(super) fn is_conflict(reply: &Reply) -> bool {
    (reply.json.as_ref()).is_some_and(|json| json.get(REBASE_CONFLICT).is_some())
}

/// The session title for a landed ticket: `✅ [<ticket>] <ticket title>`, the title that
/// `ignite start` printed with its working emoji. When the hub cannot be asked, only the ticket
/// ID follows the emoji.
pub(super) fn done_title(ctx: &Context, ticket: &TicketId) -> String {
    match ctx.hub.ticket(ticket) {
        Ok(detail) => {
            let title = detail.ticket.title.lines().next().unwrap_or("").trim();
            format!("✅ [{ticket}] {title}")
        }
        Err(_) => format!("✅ [{ticket}]"),
    }
}

impl Landing {
    /// The reply of a landing that has pushed and settled.
    pub(super) fn reply(
        ctx: &Context,
        record: &LandingRecord,
        settled: Settled,
        summary: Option<&Summary>,
        note: Option<&str>,
    ) -> Reply {
        let Settled {
            closed,
            released,
            problems,
        } = settled;
        let ticket = &record.landed.ticket;
        let staging = &ctx.config.repository.staging;
        let mut lines = Vec::new();
        if let Some(summary) = summary {
            lines.push(line(
                "rebased",
                format!(
                    "onto {staging} {} ({} commits landed since start)",
                    short(&summary.tip),
                    summary.landed_since
                ),
            ));
            if let Some(formatted) = &summary.formatted {
                lines.extend(formatted.line());
                lines.extend(formatted.warnings());
            }
            let gate_s = if let Some(run) = &summary.express {
                lines.push(run.line());
                run.ran.iter().map(|(_, seconds)| seconds).sum()
            } else {
                lines.extend(built_lines(&summary.gated.run));
                lines.extend(gate_lines(&summary.gated));
                summary.gated.seconds
            };
            lines.extend(summary.timeline.lines(ctx.clock.now(), gate_s));
        }
        lines.push(line(
            "landed",
            format!(
                "{} on {staging}; {closed}; {released}",
                short(&record.commit)
            ),
        ));
        // Which emergency, if any, the check just before the push heard, so a landing that
        // reached the branch during one can be explained from its output and from the hub.
        if let Some(heard) = &record.landed.work.emergency_heard {
            lines.push(line("emergency", heard.describe()));
        }
        if let Some(release) = summary.and_then(|summary| summary.release.clone()) {
            lines.push(release);
        }
        lines.extend(problems);
        lines.push(line("title", done_title(ctx, ticket)));
        // A landing that moved the release names the wait for it to reach every machine.
        let (next, deploy) = crate::deploy::landed_next(
            ctx.config.repository.release.as_deref(),
            summary
                .and_then(|s| s.release.as_ref())
                .map(|(_, r)| r.as_str()),
            &record.commit,
        );
        // Checks left out as known-failing are not this ticket's to fix.
        let next = if summary.is_some_and(|s| !s.gated.known_failing.is_empty()) {
            format!(
                "{next}; fix none of the known-failing checks and take none of their \
                 regression tickets (`ignite guide blocked`)"
            )
        } else {
            next
        };
        lines.push(line("next", next));
        let budget = summary.and_then(|s| s.gated.budget.as_ref());
        Reply {
            exit: Exit::Success,
            text: render(&lines),
            json: Some(json!({
                "ticket": ticket,
                "commit": record.commit,
                "note": note,
                "passes": summary.map(|s| s.passes),
                "from_cache": summary.map(|s| s.gated.run.from_cache),
                "ran": summary.map(|s| s.gated.run.ran),
                "left_to_tip": summary.map(|s| s.gated.left),
                "deferred_families": summary.map(|s| s.gated.deferred.clone()),
                "checks_s": summary.map(|s| s.gated.run.wall_s),
                "build_s": summary.map(|s| s.gated.run.builds.iter().map(|b| b.wall_s).sum::<f64>()),
                "budget_billions": budget.map(crate::checks::GateBudget::billions),
                "rate": budget.map(|b| b.rate),
                "closed": closed == "ticket closed",
                "deploy": deploy,
                "express": summary.is_some_and(|s| s.express.is_some()),
                "formatted": summary.and_then(|s| s.formatted.as_ref()).and_then(|f| f.commit.clone()),
                "express_carried": summary.is_some_and(|s| s.express.as_ref().is_some_and(|r| r.carried)),
                "landing": summary.map(|s| s.timeline.json(ctx.clock.now())),
            })),
            handle: None,
        }
    }
}

/// What step 7 did, for the landing's output.
pub(super) struct Settled {
    pub closed: String,
    pub released: String,
    pub problems: Vec<(String, String)>,
}

/// What a landing did besides step 7, for its output.
pub(super) struct Summary {
    pub tip: Commit,
    pub landed_since: u32,
    pub passes: u32,
    pub gated: GateRun,
    pub release: Option<(String, String)>,
    pub express: Option<ExpressRun>,
    pub formatted: Option<Formatted>,
    pub timeline: Timeline,
}
