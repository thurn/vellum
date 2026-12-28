//! A landing refused only by checks that fail on `staging` too waits for the fleet to verify them.
//!
//! In a cloud container a failure on `staging` counts only once a fleet machine has seen it, so
//! the hub answers the landing's report with a request that a fleet worker runs (see "Landing" in
//! `docs/ignite.md`). Such a landing used to end, and its worker released the ticket until the
//! request closed. Between 2026-12-22 and 2026-12-24 that happened 31 times. The answers came in
//! 4 to 23 minutes, but the ticket then went to a new container without build outputs, and landed
//! a median of 125 minutes after the release.
//!
//! Now the refused reply carries the questions the fleet still has to answer ([`FLEET_CHECKS`]),
//! and [`Landing::after_fleet`] asks the hub about them every [`POLL_S`] seconds. The landing has
//! ended by then, so it holds no `staging` lease, no landing tree and no cores. Once every check
//! is answered the landing begins again in the same command, as another `ignite land` would: what
//! passed comes from the result cache, and a confirmed failure is left out as known to fail. A
//! check that the fleet passed sends the failure back to the worker at once.
//!
//! Only the hub of a cloud session answers with a request. A fleet machine verifies the failure
//! itself, so its landings never wait here.

use std::ops::ControlFlow::{self, Break, Continue};

use serde_json::json;

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::client::{Reply, Request};
use ignite_core::protocol::hub::BaselineResolution;

use super::replies::{fleet_only_next, stopped};
use super::{LandArgs, Landing, line};
use crate::checks::verbs::render;
use crate::checks::{FleetQuestion, UnfiledRegression};
use crate::server::Context;
use crate::steps;

/// The field of a refused landing's JSON that lists what it asked the fleet, when nothing else
/// refuses it: a [`FleetQuestion`] for each check, whose `waiting` names the request.
pub(super) const FLEET_CHECKS: &str = "fleet_checks";

/// How often a waiting landing asks the hub.
const POLL_S: f64 = 5.0;

/// Refresh the local staging ref every half minute, as the gate watcher does.
const FETCH_EVERY: u32 = 6;

/// Every this many questions, the landing also asks whether an emergency refuses it.
const FROZEN_EVERY: u32 = 12;

/// How long a landing waits for one answer. The slowest of the first five requests that were
/// filed at P0 took 23 minutes. A longer wait costs more than releasing the ticket would.
const LIMIT_S: f64 = 30.0 * 60.0;

/// How many times one landing waits. `staging` can move to other inputs of the same check before
/// the landing uses an answer, and it then has to ask again.
const MAX_WAITS: u32 = 3;

/// What the fleet still has to answer when every check of `refusing` waits for it, and `None`
/// when anything else refuses the landing. Each item is a check and why its regression is unfiled.
pub(super) fn questions<'a>(
    refusing: impl Iterator<Item = Option<&'a UnfiledRegression>>,
) -> Option<Vec<FleetQuestion>> {
    let asked: Vec<_> = refusing
        .map(|problem| match problem {
            Some(UnfiledRegression::Verification { question, .. }) => question.as_deref().cloned(),
            _ => None,
        })
        .collect::<Option<_>>()?;
    (!asked.is_empty()).then_some(asked)
}

/// The `next` line of a landing refused only by checks that wait on the request `blocker`.
pub(super) fn hold_next(blocker: &TicketId) -> String {
    format!(
        "ignite release --hold-until {blocker} -m \"<note>\"; every failure also fails on \
         staging and waits on {blocker}, so the hub keeps the branch and returns this \
         ticket to the pool when {blocker} closes, and landing again then runs only what \
         the commits landed meanwhile touch"
    )
}

/// What the hub knows about the checks a landing waits for.
enum Answer {
    Pending,
    /// The fleet has answered for every check, and the landing compares them again.
    Complete,
    /// The fleet passed these on `staging`, so only the fleet can judge the change.
    Passed(Vec<CheckName>),
}

/// A pass only explains the container failure while the inputs still match. A changed
/// input or an uncertain diff sends the landing back through the current gate.
fn still_applies(ctx: &Context, question: &FleetQuestion) -> bool {
    let Ok(tip) = ctx.git.tip(&ctx.config.repository.staging) else {
        return false;
    };
    let base = &question.report.baseline;
    if *base == tip {
        return true;
    }
    let Ok(paths) = ctx.git.changed(base, &tip) else {
        return false;
    };
    let changed = ChangedPaths::new(&paths);
    !question.inputs.is_empty() && !affected(question, &changed)
}

fn affected(question: &FleetQuestion, changed: &ChangedPaths) -> bool {
    question
        .inputs
        .iter()
        .any(|path| changed.contains(path) || changed.holds_within(path))
}

/// A fix can land while the fleet is building. Compare changed inputs again in
/// the gate without waiting for the old result. A tip move alone proves nothing,
/// and an unreadable diff leaves every question pending.
fn discard_changed(
    ctx: &Context,
    questions: &mut Vec<FleetQuestion>,
    seen: &mut Option<Commit>,
    fetch: bool,
) {
    let staging = &ctx.config.repository.staging;
    let tip = if fetch {
        ctx.git.tip(staging)
    } else {
        ctx.git.known_tip(staging)
    };
    let Ok(tip) = tip else { return };
    if let Some(previous) = seen.as_ref()
        && previous != &tip
    {
        let Ok(paths) = ctx.git.changed(previous, &tip) else {
            return;
        };
        let changed = ChangedPaths::new(&paths);
        questions.retain(|question| !affected(question, &changed));
    }
    *seen = Some(tip);
}

fn ask(ctx: &Context, questions: &mut Vec<FleetQuestion>) -> Answer {
    let mut passed = Vec::new();
    // Each poll is read-only. Once a check has an answer, only the next gate needs
    // to ask about it again, with the key computed at the new tip.
    questions.retain(
        |question| match ctx.hub.resolve_cloud_baseline(Some(&question.report)) {
            Ok(Some(BaselineResolution::Passed)) => {
                if still_applies(ctx, question) {
                    passed.push(question.report.key.check.clone());
                }
                false
            }
            Ok(Some(BaselineResolution::Repair { .. } | BaselineResolution::Moved { .. })) => false,
            Ok(Some(BaselineResolution::Verification { .. }) | None) | Err(_) => true,
        },
    );
    if !passed.is_empty() {
        Answer::Passed(passed)
    } else if questions.is_empty() {
        Answer::Complete
    } else {
        Answer::Pending
    }
}

/// `refused` once the fleet passed `checks` on `staging`: its `next` line sends the ticket to the
/// fleet instead of holding it for the request.
fn passed_on_fleet(mut refused: Reply, checks: &[CheckName]) -> Reply {
    let names: Vec<&str> = checks.iter().map(CheckName::as_str).collect();
    let next = fleet_only_next();
    let answer = render(&[
        line(
            "fleet",
            format!(
                "a fleet machine has since passed {} on staging, so the failure is the \
                 container's and only the fleet can tell whether this change breaks it",
                names.join(", ")
            ),
        ),
        line("next", next.clone()),
    ]);
    let old = refused
        .json
        .as_ref()
        .and_then(|json| json["next"].as_str())
        .map(|old| render(&[line("next", old)]));
    refused.text = match old.filter(|old| refused.text.contains(old.trim_end())) {
        Some(old) => refused.text.replace(old.trim_end(), answer.trim_end()),
        None => format!("{}\n{answer}", refused.text.trim_end()),
    };
    if let Some(json) = refused.json.as_mut().and_then(|json| json.as_object_mut()) {
        json.insert("next".to_owned(), json!(next));
        json.remove(FLEET_CHECKS);
    }
    refused
}

impl Landing {
    pub(super) fn land(&self, ctx: &Context, req: &Request, args: &LandArgs) -> Reply {
        let mut waits = 0;
        loop {
            let mut current = ctx.clone();
            crate::manifests::refresh_tip_policy(&mut current);
            let ctx = &current;
            self.deliver_pending(ctx, |_, _| {}, || self.trees.dispatch_pressure());
            let landed = self.stacked_or_regular(ctx, req, args);
            let reply = landed.unwrap_or_else(|stop| *stop);
            self.note_conflict(ctx, &reply);
            if let ControlFlow::Break(reply) = self.after_fleet(ctx, reply, &mut waits) {
                let now = ctx.clock.now();
                self.records.note_refusal(&reply, now);
                self.records.report_end(ctx, &reply);
                return super::timeline::with_waits(reply, now);
            }
        }
    }

    /// What to do after the landing ended with `reply`: `Break` with the reply to give, or
    /// `Continue` to land again, when only checks that the fleet has now answered for refused it.
    /// `waits` counts the times this landing has waited.
    pub(super) fn after_fleet(
        &self,
        ctx: &Context,
        reply: Reply,
        waits: &mut u32,
    ) -> ControlFlow<Reply> {
        let mut questions: Vec<FleetQuestion> = reply
            .json
            .as_ref()
            .and_then(|json| json.get(FLEET_CHECKS))
            .and_then(|asked| serde_json::from_value(asked.clone()).ok())
            .unwrap_or_default();
        if questions.is_empty() || *waits >= MAX_WAITS {
            return Break(reply);
        }
        let Ok(held) = self.held_tree(ctx, false) else {
            return Break(reply);
        };
        let Some(session) = held.session.clone() else {
            return Break(reply);
        };
        *waits += 1;
        steps::step("every failure is on staging too, so only the fleet's answer is missing");
        let waiting = steps::waiting(describe(&questions));
        let mut seen = ctx.git.known_tip(&ctx.config.repository.staging).ok();
        let began = ctx.clock.now();
        let mut asked = 0;
        loop {
            if steps::stop_requested() {
                return Break(*stopped());
            }
            if ctx.clock.now().seconds_since(began) >= LIMIT_S {
                return Break(reply);
            }
            (self.pause)(POLL_S);
            if steps::stop_requested() {
                return Break(*stopped());
            }
            asked += 1;
            if asked % FROZEN_EVERY == 0
                && let Some(refusal) =
                    self.frozen_mid_gate(ctx, &held, &session, &held.ticket, &|| false)
            {
                return Break(*refusal);
            }
            let pending = questions.len();
            discard_changed(ctx, &mut questions, &mut seen, asked % FETCH_EVERY == 0);
            match ask(ctx, &mut questions) {
                Answer::Pending => {
                    if questions.len() != pending {
                        waiting.update(&describe(&questions), None, None);
                    }
                }
                Answer::Complete => return Continue(()),
                Answer::Passed(checks) => return Break(passed_on_fleet(reply, &checks)),
            }
        }
    }
}

/// What the wait is for. `steps::waited::cause` knows it by its first words.
fn describe(questions: &[FleetQuestion]) -> String {
    let mut requests: Vec<&str> = questions
        .iter()
        .filter_map(|question| question.report.waiting.as_ref().map(TicketId::as_str))
        .collect();
    requests.sort_unstable();
    requests.dedup();
    let checks = match questions {
        [one] => one.report.key.check.to_string(),
        [first, rest @ ..] => format!("{} and {} more", first.report.key.check, rest.len()),
        [] => String::new(),
    };
    format!(
        "the fleet's answer about {checks} on staging ({}), via POST {}, for up to {:.0} minutes",
        requests.join(", "),
        crate::cloud_hub::BASELINE_PATH,
        LIMIT_S / 60.0
    )
}
