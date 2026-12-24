//! The report of a check that failed and then passed on the same inputs, and what the failed
//! try said about why it failed.

use std::fs;
use std::path::Path;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::manifest::Family;
use ignite_core::protocol::hub::{FlakyReport, output_tail};
use ignite_core::protocol::{Class, Outcome};

use super::{Keyed, Reported};
use crate::server::Context;

/// What the try in which a check first failed said beyond the failure itself.
#[derive(Debug, Default)]
pub(super) struct FirstTry {
    /// Both completed attempts reported a harness failure on these inputs.
    pub confirmed_harness: bool,
    /// A signal or a cancellation ended the check, not its own failure: the adapter said so,
    /// or a signal ended the whole command.
    pub interrupted: bool,
    /// How many checks failed in that command.
    pub failed_in_command: u32,
    /// Captured output of this check from that command, when the adapter has it.
    diagnostic: Option<String>,
}

impl FirstTry {
    pub(super) fn failed(report: &mut Reported, killed: bool, failed_in_command: u32) -> Self {
        Self {
            confirmed_harness: false,
            interrupted: report.interrupted || killed,
            failed_in_command,
            diagnostic: report.diagnostic.take(),
        }
    }
}

/// The first try of a failure whose result its command stored. A second run would only print
/// that result, so the caller counts this run as the confirming one too.
pub(super) fn stored(
    report: Option<&Reported>,
    failed_in_command: u32,
) -> Option<(Reported, FirstTry)> {
    let mut report = report?.clone();
    let first = FirstTry::failed(&mut report, false, failed_in_command);
    Some((report, first))
}

/// How many different checks `reported` says failed in one command.
pub(super) fn failed_checks(reported: &[Reported]) -> u32 {
    let mut failing: Vec<&str> = reported
        .iter()
        .filter(|r| r.outcome == Outcome::Fail)
        .map(|r| r.check.as_str())
        .collect();
    failing.sort_unstable();
    failing.dedup();
    u32::try_from(failing.len()).unwrap_or(u32::MAX)
}

/// The report of `keyed`, which failed in the run whose output is `output` and then passed.
///
/// A flaky report names its command by the machine and the path of the failed run's saved
/// output, which is the same for every check that failed in that run, so the hub can tell
/// one fault of the machine that made many checks flake from flaky checks. `ticket` is the
/// ticket whose tree ran the command (see [`ticket_of`]).
pub(super) fn report(
    ctx: &Context,
    commit: Commit,
    keyed: &Keyed,
    family: &Family,
    output: Option<&Path>,
    first: &FirstTry,
    ticket: Option<TicketId>,
) -> FlakyReport {
    let summary = output
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| output_tail(&text))
        .unwrap_or_default();
    // Put the check's output last so it survives both this tail and the hub's ticket excerpt.
    let excerpt = match &first.diagnostic {
        Some(diagnostic) => output_tail(
            format!(
                "{summary}\n\nCaptured output from {}:\n{diagnostic}",
                keyed.key.check
            )
            .trim_start(),
        )
        .unwrap_or_default(),
        None => summary,
    };
    FlakyReport {
        check: keyed.key.check.clone(),
        hash: keyed.key.hash.clone(),
        commit,
        machine: ctx.machine.clone(),
        always: family.always,
        command: output.map_or_else(String::new, |o| format!("{}:{}", ctx.machine, o.display())),
        output: excerpt,
        interrupted: first.interrupted,
        failed_in_command: first.failed_in_command,
        ticket,
    }
}

/// The ticket a flake in a run of `class` belongs to: the ticket whose tree ran it, for a
/// worker's own command or a landing gate. Such a run checks that ticket's uncommitted or
/// unlanded changes, which may add the very test that flaked, so its flake is that ticket's to
/// fix and not the check family's. Tip verification and the other classes run shared commits,
/// so their flakes stay with the family.
pub(super) fn ticket_of(class: Class, options_ticket: Option<&TicketId>) -> Option<TicketId> {
    match class {
        Class::Agent | Class::Land => options_ticket.cloned().or_else(crate::steps::ticket),
        Class::Tip | Class::Batch | Class::Idle => None,
    }
}
