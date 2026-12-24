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

use ignite_core::ids::{CheckName, TicketId};
use ignite_core::protocol::client::Reply;
use ignite_core::protocol::hub::{BaselineFailure, BaselineResolution};

use super::replies::{fleet_only_next, stopped};
use super::{Landing, line};
use crate::checks::UnfiledRegression;
use crate::checks::verbs::render;
use crate::server::Context;
use crate::steps;

/// The field of a refused landing's JSON that lists what it asked the fleet, when nothing else
/// refuses it: a [`BaselineFailure`] for each check, whose `waiting` names the request.
pub(super) const FLEET_CHECKS: &str = "fleet_checks";

/// How often a waiting landing asks the hub.
const POLL_S: f64 = 30.0;

/// Every this many questions, the landing also asks whether an emergency refuses it.
const FROZEN_EVERY: u32 = 2;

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
) -> Option<Vec<BaselineFailure>> {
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

fn ask(ctx: &Context, questions: &[BaselineFailure]) -> Answer {
    let mut passed = Vec::new();
    let mut pending = false;
    for question in questions {
        match ctx.hub.resolve_cloud_baseline(Some(question)) {
            Ok(Some(BaselineResolution::Passed)) => passed.push(question.key.check.clone()),
            Ok(Some(BaselineResolution::Repair { .. } | BaselineResolution::Moved { .. })) => {}
            // A hub that does not answer now may answer the next time.
            Ok(Some(BaselineResolution::Verification { .. }) | None) | Err(_) => pending = true,
        }
    }
    if !passed.is_empty() {
        Answer::Passed(passed)
    } else if pending {
        Answer::Pending
    } else {
        Answer::Complete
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
    /// What to do after the landing ended with `reply`: `Break` with the reply to give, or
    /// `Continue` to land again, when only checks that the fleet has now answered for refused it.
    /// `waits` counts the times this landing has waited.
    pub(super) fn after_fleet(
        &self,
        ctx: &Context,
        reply: Reply,
        waits: &mut u32,
    ) -> ControlFlow<Reply> {
        let questions: Vec<BaselineFailure> = reply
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
        let _waiting = steps::waiting(describe(&questions));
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
            match ask(ctx, &questions) {
                Answer::Pending => {}
                Answer::Complete => return Continue(()),
                Answer::Passed(checks) => return Break(passed_on_fleet(reply, &checks)),
            }
        }
    }
}

/// What the wait is for. `steps::waited::cause` knows it by its first words.
fn describe(questions: &[BaselineFailure]) -> String {
    let mut requests: Vec<&str> = questions
        .iter()
        .filter_map(|question| question.waiting.as_ref().map(TicketId::as_str))
        .collect();
    requests.sort_unstable();
    requests.dedup();
    let checks = match questions {
        [one] => one.key.check.to_string(),
        [first, rest @ ..] => format!("{} and {} more", first.key.check, rest.len()),
        [] => String::new(),
    };
    format!(
        "the fleet's answer about {checks} on staging ({}), for up to {:.0} minutes",
        requests.join(", "),
        LIMIT_S / 60.0
    )
}
