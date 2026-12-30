//! Checks that a landing on the exact tip sets aside: they fail with the change and on `staging`
//! too, but `staging` moved before their regressions could be filed.
//!
//! A check that fails on `staging` is filed only while no newer commit may have fixed it. The
//! landing used to run such a check again on each newer tip, up to five times, and then threw
//! the pass away with every result of the check's family. On 2026-12-24 a cloud landing lost two
//! passes in a row that way, 82 minutes. In the second one, 25 of 42 minutes were runs of the
//! same failing test on four `staging` commits.
//!
//! Now the gate goes on without the check, so everything else is judged once and carried over.
//! The pass cannot push, because `staging` has moved. The next one first runs only the checks
//! set aside, on its new tip ([`Landing::judge_set_aside`]), before anything else can move it:
//!
//! - One that fails there is filed and left out of the gate as known to fail.
//! - One that does not runs with the change as well. If it passes, the gate goes on without
//!   judging its family again. If it does not, the gate judges the family, and refuses the
//!   landing in the usual way when the change is at fault.
//! - When `staging` has moved again, the pass ends, and the next one asks again.
//!
//! Nothing is pushed while a check is set aside. In a cloud container only the fleet can confirm
//! the failure, and it can do so at an older commit. So the landing asks the fleet at once, and
//! the next pass may already find the regression filed.

use std::sync::{Mutex, PoisonError};

use ignite_core::ids::{CheckName, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;

use super::base::{
    ConfirmError, Pass, describe_unresolved, file_confirmed_failures, verify_superseded,
};
use super::comparison::Question;
use super::env::CheckVerdict;
use super::evidence::Passes;
use super::passes::Passed;
use super::turn::Turns;
use super::{Landing, Stop, line, replies::stopped, stop};
use crate::checks::{CheckRun, Excused, Failure, GateRun, UnfiledRegression};
use crate::server::Context;
use crate::steps;
use ignite_core::protocol::client::Exit;

/// What one pass set aside, for the landing to take when its gate has ended.
#[derive(Default)]
pub(super) struct SetAside(Mutex<Found>);

#[derive(Default)]
struct Found {
    /// The result key each check failed under with the change.
    keys: Vec<ResultKey>,
    /// How long running them on `staging` took.
    seconds: f64,
}

/// What a pass found out about the checks that the one before it set aside.
pub(super) enum Judged {
    /// The gate may run.
    Settled(Settled),
    /// `staging` moved again before their regressions could be filed.
    Moved,
    /// They refuse the landing, which only the fleet's answer or another filing can change.
    Refused(Box<GateRun>),
}

#[derive(Default)]
pub(super) struct Settled {
    /// Those that fail on `staging`, each with its regression ticket.
    pub known: Excused,
    /// Those that pass with the change.
    pub passed: Vec<(CheckName, Outcome)>,
    /// Those whose whole family the gate has to judge again.
    pub again: Vec<CheckName>,
}

impl SetAside {
    /// Sets `failed` aside, which failed under `keys` with the change, and leaves them out of the
    /// gate under the landing's `ticket`. `false` when one of them has no key, so that nothing
    /// could be reported about it later.
    fn add(
        &self,
        failed: &[CheckName],
        keys: &[ResultKey],
        ticket: &TicketId,
        seconds: f64,
        excused: &mut Excused,
    ) -> bool {
        let keys: Vec<ResultKey> = failed
            .iter()
            .filter_map(|check| keys.iter().find(|key| key.check == *check).cloned())
            .collect();
        if keys.len() != failed.len() {
            return false;
        }
        excused.extend(failed.iter().map(|check| (check.clone(), ticket.clone())));
        let mut found = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        found.keys.extend(keys);
        found.seconds += seconds;
        true
    }

    /// Hands what this pass set aside to `turns`, for the next pass. Returns why this pass cannot
    /// land, or `None` when it set nothing aside. Call it however the gate ended, unless the landing
    /// ends too: the checks stay left out of every gate until a pass judges them.
    pub(super) fn end_pass(self, turns: &mut Turns) -> Option<String> {
        let found = self.0.into_inner().unwrap_or_else(PoisonError::into_inner);
        if found.keys.is_empty() {
            return None;
        }
        turns.note_on_staging(found.seconds);
        turns.fails_on_staging = found.keys;
        Some(cause(&turns.fails_on_staging))
    }
}

/// Why a pass ended that could not file the failures of `keys`.
pub(super) fn cause(keys: &[ResultKey]) -> String {
    let names: Vec<&str> = keys.iter().map(|key| key.check.as_str()).collect();
    format!(
        "staging advanced during the baseline check of {}, which the next pass runs first",
        names.join(", ")
    )
}

impl Landing {
    /// Settles `failed`, which fail with the change and at the tip the pass was rebased onto,
    /// once `staging` has moved past that tip. `true` when they are set aside and the gate can go
    /// on without them. `false` leaves the decision to the caller; `gated` then holds the
    /// fleet's answer if it passed one of them, which refuses the landing.
    pub(super) fn set_aside(
        ctx: &Context,
        pass: &Pass<'_>,
        failed: &[&CheckVerdict],
        gated: &mut GateRun,
        seconds: f64,
        excused: &mut Excused,
    ) -> bool {
        let (Some(aside), Some(ticket)) = (pass.set_aside, &pass.options.ticket) else {
            return false;
        };
        let keys = &gated.run.failed_keys;
        if let Some(asked) = verify_superseded(ctx, &pass.rebased.onto, failed, keys.iter())
            && asked
                .values()
                .any(|problem| *problem == UnfiledRegression::Passed)
        {
            gated.unfiled_regressions = asked;
            return false;
        }
        let failed: Vec<CheckName> = failed
            .iter()
            .map(|verdict| verdict.check.clone())
            .filter(|check| !excused.contains_key(check))
            .collect();
        let set = aside.add(&failed, keys, ticket, seconds, excused);
        if set {
            steps::step(format!(
                "going on without {} failing on {} too, which has moved",
                match failed.len() {
                    1 => failed[0].to_string(),
                    n => format!("{n} checks"),
                },
                ctx.config.repository.staging
            ));
        }
        set
    }

    /// Runs the checks that `turns` holds as set aside on the tip `pass` was rebased onto, and
    /// those that do not fail there with the change as well. `held` are the switched-off checks
    /// the ticket has to pass in the gate itself. Returns also how long the runs on `staging`
    /// took. `Err` when the landing was stopped, or its turn reached its limit.
    pub(super) fn judge_set_aside(
        &self,
        ctx: &Context,
        pass: &Pass<'_>,
        turns: &Turns,
        held: &[CheckName],
    ) -> Result<(Judged, f64), Stop> {
        let keys = &turns.fails_on_staging;
        let checks: Vec<CheckName> = keys.iter().map(|key| key.check.clone()).collect();
        let onto = &pass.rebased.onto;
        let ticket = pass.options.ticket.as_ref();
        let began = ctx.clock.now();
        let own = |check: &CheckName| pass.own.contains(check);
        // A landing in its turn holds the lease, so it never waits for another's comparison.
        let question = Question {
            express: None,
            onto,
            ticket,
            checks: &checks,
            refuses_regression: &own,
            waits: !turns.has_turn(),
            passes: Passes::Ignored,
            retry: None,
        };
        let compared = self
            .compare_once(ctx, &question, |left, settled| {
                self.at_base(ctx, pass, onto, left, settled)
            })
            .map_err(|why| {
                stop(
                    Exit::Conflict,
                    &[
                        line(
                            "failed",
                            format!("{} was not compared with the tip: {why}", names(&checks)),
                        ),
                        line("next", "run ignite land again: it keeps what has passed"),
                    ],
                )
            })?;
        let seconds = ctx.clock.now().seconds_since(began).max(0.0);
        if steps::stop_requested() {
            return Err(stopped());
        }
        let mut settled = Settled {
            known: compared.known,
            ..Settled::default()
        };
        let failing: Vec<&CheckVerdict> = compared
            .verdicts
            .iter()
            .filter(|verdict| verdict.outcome == Outcome::Fail)
            .collect();
        let mut unfiled = std::collections::BTreeMap::new();
        if !failing.is_empty() {
            let filed = file_confirmed_failures(
                ctx,
                onto,
                &failing,
                keys.iter(),
                pass.doubted,
                &mut settled.known,
            );
            match filed {
                Ok(problems) => unfiled = problems,
                Err(ConfirmError::Moved(_)) => {
                    match verify_superseded(ctx, onto, &failing, keys.iter()) {
                        Some(problems) => unfiled = problems,
                        None => return Ok((Judged::Moved, seconds)),
                    }
                }
                Err(ConfirmError::TipError(error)) => {
                    return Err(Box::new(crate::server::error_reply(&error)));
                }
            }
        }
        if !unfiled.is_empty() {
            let refused = refused(ctx, pass, &failing, unfiled);
            return Ok((Judged::Refused(Box::new(refused)), seconds));
        }
        let left: Vec<CheckName> = checks
            .into_iter()
            .filter(|check| !settled.known.contains_key(check))
            .collect();
        // The gate itself must see a switched-off check pass, or the check stays off.
        let (gate, alone): (Vec<_>, Vec<_>) = left.into_iter().partition(|c| held.contains(c));
        settled.again = gate;
        if !alone.is_empty() {
            steps::step(format!("running {} with the change", names(&alone)));
            let verdicts = self.gate.run_checks(ctx, pass.tree, &alone, pass.options);
            if steps::stop_requested() {
                return Err(stopped());
            }
            for check in alone {
                let outcome = verdicts
                    .iter()
                    .find(|v| v.check == check)
                    .map(|v| v.outcome);
                match outcome {
                    Some(outcome @ (Outcome::Pass | Outcome::Flaky)) => {
                        settled.passed.push((check, outcome));
                    }
                    _ => settled.again.push(check),
                }
            }
        }
        Ok((Judged::Settled(settled), seconds))
    }
}

impl Settled {
    /// Brings `excused` and `last`, the gate that ran without the checks, up to date with what
    /// was found, for the gate that runs next. `keys` are the checks that were set aside.
    pub(super) fn apply(
        self,
        keys: &[ResultKey],
        excused: &mut Excused,
        last: &mut Option<Passed>,
    ) {
        for key in keys {
            excused.remove(&key.check);
        }
        if let Some(last) = last {
            last.settle(keys, &self);
        }
        excused.extend(self.known);
    }
}

/// The gate that refuses the landing for `failing`, whose regressions are `unfiled`.
fn refused(
    ctx: &Context,
    pass: &Pass<'_>,
    failing: &[&CheckVerdict],
    unfiled: std::collections::BTreeMap<CheckName, UnfiledRegression>,
) -> GateRun {
    let failed: Vec<CheckName> = unfiled.keys().cloned().collect();
    let verdicts: Vec<CheckVerdict> = failing.iter().map(|v| (*v).clone()).collect();
    let refusing = verdicts.iter().filter(|v| failed.contains(&v.check));
    let mut gated = GateRun {
        run: CheckRun {
            failures: refusing
                .map(|verdict| Failure {
                    check: verdict.check.clone(),
                    outcome: Outcome::Fail,
                    at: None,
                    message: Some(verdict.output.clone()),
                    output: None,
                    reason: None,
                })
                .collect(),
            ..CheckRun::default()
        },
        unfiled_regressions: unfiled,
        ..GateRun::default()
    };
    let staging = &ctx.config.repository.staging;
    describe_unresolved(&mut gated, &failed, &verdicts, pass, false, staging);
    gated
}

fn names(checks: &[CheckName]) -> String {
    let names: Vec<&str> = checks.iter().map(CheckName::as_str).collect();
    names.join(", ")
}
