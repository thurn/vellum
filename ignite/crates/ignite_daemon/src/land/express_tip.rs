//! Whether the tests that refuse an express landing fail on the integration branch as well.
//!
//! The express commands stop at the first one that fails and say nothing about the tip. On
//! December 23, 2026 a test that fails on every Mac reached the branch from a Linux container.
//! The next express landing on a Mac was told to fix it in its tree. It did, and lost its landing
//! half an hour later to a conflict with the fix another ticket had made meanwhile.
//!
//! So the tests that failed run once more at the tip, as a gate's failures do
//! (`Landing::compare_once`). An exact comparison can answer for a test, and one that
//! fails there and has none gets one. The landing is refused either way, because its commit
//! becomes Ignite's release, but the refusal says whose failure it is and which ticket has it.

use super::lint_names::lint_names;
use ignite_core::config::{Express, Os};
use ignite_core::ids::{CheckName, TicketId};
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::Reply;
use ignite_core::protocol::hub::LandRefusal;
use ignite_core::protocol::hub::{ComparedCheck, KnownCheck};

use super::base::file_confirmed_failures;
use super::comparison::Question;
use super::evidence::Passes;
use super::express::{ExpressRun, failed_express};
use super::possibly_fixed::Doubted;
use super::verification::hold_next;
use super::{Landing, Rebased, line, short};
use crate::checks::{Excused, RunOptions};
use crate::server::Context;
use crate::steps;

/// The most failed tests that are run at the tip. A change that breaks more broke them itself.
const MOST_COMPARED: usize = 10;

/// What the tip says of the tests that failed.
struct AtTip {
    /// The `tip` lines of the refusal.
    lines: Vec<(String, String)>,
    /// What to do next, when none of the failures is the change's.
    next: Option<String>,
    /// The failed tests that fail at the tip too.
    failing: Vec<String>,
}

/// The candidate always ran. Only the explanation of its failure can be reused.
pub(super) struct Evidence {
    pub command: Option<String>,
    changed: Option<ChangedPaths>,
}

impl Evidence {
    fn new(
        ctx: &Context,
        rebased: &Rebased,
        express: &Express,
        run: &ExpressRun,
        options: &RunOptions,
    ) -> Self {
        let command = run.failure.as_ref().and_then(|(command, _)| {
            if options.rerun || !express.commands.contains(command) || run.ran.last()?.0 != *command
            {
                return None;
            }
            serde_json::to_string(&(
                command,
                express,
                run.cores,
                Os::current()?,
                std::env::consts::ARCH,
                &ctx.config.gate,
                options.manifest_stage(),
            ))
            .ok()
            .map(|settings| ignite_core::hash::text_hash(&[&settings]).to_string())
        });
        Self {
            command,
            changed: ctx
                .git
                .changed(&rebased.onto, &rebased.head)
                .ok()
                .map(|paths| ChangedPaths::new(&paths)),
        }
    }

    /// Require the very same base commit, including manifests and newly added
    /// inputs. A matching test name alone cannot justify holding another ticket.
    pub(super) fn confirmed<'a>(
        &self,
        question: &Question<'_>,
        row: &'a KnownCheck,
        ticket: &TicketId,
    ) -> Option<&'a ComparedCheck> {
        let run = row.runs.iter().find(|r| r.commit == *question.onto)?;
        let verdict = run.verdict.as_ref()?;
        let key = verdict.failed_key.as_ref()?;
        let changed = self.changed.as_ref()?;
        if run.ticket == *ticket
            || run.superseded
            || verdict.outcome != Outcome::Fail
            || verdict.express.as_ref()? != self.command.as_ref()?
            || verdict.check != row.check
            || key.check != row.check
            || key.platform != verdict.platform
            || key.platform.is_some_and(|os| Some(os) != Os::current())
            || verdict.inputs.is_empty()
            || verdict.inputs.iter().any(|path| changed.holds_within(path))
            || row.passes.iter().any(|p| p.ran_on() == question.onto)
            || row.verified.iter().any(|v| {
                v.commit == *question.onto && (v.outcome != Outcome::Fail || v.hash != key.hash)
            })
            || row.repairs.contains(question.onto)
            || (question.refuses_regression)(&row.check)
        {
            return None;
        }
        Some(verdict)
    }
}

impl Landing {
    /// The refusal of a landing whose express commands failed, with what its failed tests do at
    /// the tip it was rebased onto.
    pub(super) fn refused_express(
        &self,
        ctx: &Context,
        rebased: &Rebased,
        express: &Express,
        run: &ExpressRun,
        options: &RunOptions,
    ) -> Reply {
        let output = run.failure.as_ref().map_or("", |(_, output)| output);
        let failed = failed_tests(express, output);
        let mut refusal = LandRefusal {
            checks: failed.iter().map(ToString::to_string).collect(),
            lints: lint_names([output]),
            ..LandRefusal::default()
        };
        // The command failed before its tests ran, or runs none.
        if failed.is_empty() {
            refusal.checks.push("express".to_owned());
        }
        if failed.is_empty() || failed.len() > MOST_COMPARED {
            return failed_express(&express.dir, run, Vec::new(), None, &refusal);
        }
        let evidence = Evidence::new(ctx, rebased, express, run, options);
        let at_tip = self.failed_at_tip(ctx, rebased, &failed, options, &evidence);
        refusal.fails_at_base = at_tip.failing;
        failed_express(&express.dir, run, at_tip.lines, at_tip.next, &refusal)
    }

    fn failed_at_tip(
        &self,
        ctx: &Context,
        rebased: &Rebased,
        failed: &[CheckName],
        options: &RunOptions,
        evidence: &Evidence,
    ) -> AtTip {
        let onto = &rebased.onto;
        let staging = &ctx.config.repository.staging;
        let ticket = options.ticket.as_ref();
        steps::step(format!(
            "running {} failed tests at the tip {}",
            failed.len(),
            short(onto)
        ));
        let holder = format!("{}:express-tip", ctx.machine);
        let question = Question {
            express: Some(evidence),
            onto,
            ticket,
            checks: failed,
            refuses_regression: &|check| {
                evidence
                    .changed
                    .as_ref()
                    .is_none_or(|changed| self.gate.edits(check, changed))
            },
            waits: true,
            passes: Passes::Ignored,
            retry: None,
        };
        let compared = self.compare_once(ctx, &question, |left, _| {
            self.checks_in_landing_tree(ctx, &holder, onto, left, options)
                .map(super::comparison::RunOutcome::Ran)
        });
        let compared = match compared {
            Ok(compared) => compared,
            Err(why) => {
                let text = format!("not compared with {staging} {}: {why}", short(onto));
                return AtTip {
                    lines: vec![line("tip", text)],
                    next: None,
                    failing: Vec::new(),
                };
            }
        };
        let mut held: Excused = compared.known;
        let broken: Vec<_> = compared
            .verdicts
            .iter()
            .filter(|verdict| verdict.outcome == Outcome::Fail)
            .collect();
        if !broken.is_empty() && !steps::stop_requested() {
            // One that cannot be filed, or that a newer tip may have fixed, is named without a
            // ticket.
            let none = std::iter::empty();
            let doubted = Doubted::default();
            let _ = file_confirmed_failures(ctx, onto, &broken, none, &doubted, &mut held);
        }
        let mut lines = Vec::new();
        let mut all_older = true;
        for check in failed {
            if let Some(before) = compared.passed.iter().find(|p| p.check == *check) {
                all_older = false;
                let text = format!(
                    "{check} passed on {staging} {}: this change fails it. It was not run there \
                     again; the next landing does that if it still fails",
                    before.place()
                );
                lines.push(line("tip", text));
                continue;
            }
            let verdict = compared.verdicts.iter().find(|v| v.check == *check);
            let at = short(onto);
            let text = match (held.get(check), verdict.map(|v| v.outcome)) {
                (Some(own), _) if Some(own) == ticket => {
                    all_older = false;
                    format!("{check} fails on {staging} {at}: this ticket is the one to fix it")
                }
                (Some(ticket), _) => {
                    format!("{check} fails on {staging} {at} without this change too ({ticket})")
                }
                (None, Some(Outcome::Fail)) => format!(
                    "{check} fails on {staging} {at} without this change too; no ticket has it"
                ),
                (None, Some(Outcome::Pass | Outcome::Flaky)) => {
                    all_older = false;
                    format!("{check} passes on {staging} {at}: this change fails it")
                }
                (None, _) if verdict.is_some_and(|v| v.absent) => {
                    all_older = false;
                    format!("{check} is not on {staging} {at}: this change adds or renames it")
                }
                (None, _) => {
                    all_older = false;
                    format!("{check} gave no verdict on {staging} {at}")
                }
            };
            lines.push(line("tip", text));
        }
        let fails = |check: &&CheckName| {
            held.contains_key(*check) || broken.iter().any(|verdict| verdict.check == **check)
        };
        let failing = failed.iter().filter(fails).map(ToString::to_string);
        AtTip {
            failing: failing.collect(),
            lines,
            next: all_older.then(|| next_for(staging, &held)),
        }
    }
}

/// What to do when every failed test fails at the tip too.
fn next_for(staging: &str, held: &Excused) -> String {
    match held.values().next() {
        Some(ticket) => hold_next(ticket),
        None => format!(
            "not this change's failure: `ignite sync` and land again in case {staging} has its \
             fix by then, and fix it in your tree only if it does not"
        ),
    }
}

/// The tests that cargo-nextest's status lines in `output` name as failed, as checks of the
/// first of the `[express]` section's families, which holds the workspace's tests. A status line
/// is `FAIL [   0.093s] ( 5/17) <binary> <test>`; a test ended by its time limit or by a signal
/// has `TIMEOUT` or the signal's name for `FAIL`.
fn failed_tests(express: &Express, output: &str) -> Vec<CheckName> {
    let Some(family) = express.families.first() else {
        return Vec::new();
    };
    let mut failed: Vec<CheckName> = output
        .lines()
        .filter_map(|text| {
            let (status, rest) = text.trim().split_once(" [")?;
            let ended = matches!(status, "FAIL" | "TIMEOUT" | "ABORT") || status.starts_with("SIG");
            let (_, named) = rest.split_once(']').filter(|_| ended)?;
            let named = named.trim_start();
            let named = match named.strip_prefix('(') {
                Some(counted) => counted.split_once(')')?.1,
                None => named,
            };
            let (binary, test) = named.trim().split_once(' ')?;
            CheckName::new(format!("{family}:{binary}::{test}")).ok()
        })
        .collect();
    failed.sort();
    failed.dedup();
    failed
}
