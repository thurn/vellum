//! P1 tickets for checks left `incomplete`: one ticket per cause, never one per check.
//!
//! - A build that failed or was refused: one ticket per product, "Build fails: <product>".
//! - A manifest entry that is invalid: one ticket per family and message.
//! - A command that ended without reporting some of its checks: one ticket per family and what
//!   its output says.
//! - A hung command, and a command that says it cannot run on a machine: one ticket per family
//!   and output.
//!
//! The signature is computed from the cause, never from a check's name, so a later sighting of
//! the same cause, or a report of another check it holds back, adds to the open ticket. An
//! older daemon sends one report per check, and every check's report of one cause has the same
//! signature, so it still files one ticket.
//!
//! A report says whether the tip being verified waits on the checks it names
//! (`IncompleteReport::holds_tip`). Such a cause keeps `master` from moving, so its ticket is filed
//! released; a later sighting that holds the tip releases a ticket still waiting for a person.
//!
//! A cause the daemon gives no reason for (`IncompleteReason::Unreported`, titled "Checks stay
//! incomplete") is often gone by the next tip: a machine that ended a command early once, or a
//! commit that a later landing fixed. Workers claimed such tickets minutes after they were
//! filed, before any later tip could show the cause gone, and closed three in a row with nothing
//! to change: a `counts` run that left 32 checks unreported on one machine and passed on the next
//! tip, and a `client-interface` family that could not be listed at one commit because of a
//! stale corpus file that the next landing corrected. So its new ticket waits
//! [`SETTLE_SECONDS`] (`defer_until`) before a worker may claim it, and [`crate::upkeep::clearing`] closes
//! it meanwhile if the checks report again.
//!
//! Three batches of `client-interface` checks exhausted their retries on shipped commits.
//! Each time a worker found the fix already on staging. The workers were right. A sweep of
//! `master` can still be running hours after staging changed, and a verified tip says nothing
//! about checks it never waited for. Give these batches the sweep's verdict bound to report
//! again. A persistent fault still reaches a worker, and a later sighting that blocks a tip
//! shortens the wait to the ordinary hour.
//!
//! Build failures have the same problem. Workers took tickets after a later landing fixed the
//! build, a clean tree built successfully, or the family listed again. New and reopened build
//! tickets give upkeep an hour to see a new result, listing, or verified tip before workers
//! can claim them. Reopening a closed ticket replaces its held checks and blocked tips with
//! those of the new sighting so stale cached checks from an earlier occurrence cannot keep the
//! reopened ticket from clearing, and automated comments or routing edits from worker or vizier
//! sessions do not block upkeep from closing an unclaimed ticket once the build recovers.
//!
//! A build report is about the source only when the source can be at fault. Daemons once also
//! reported builds that their machine never started or had ended, with only the path of a log on
//! that machine, and workers closed three such tickets in a row because the product built. The
//! alert was wrong, not the workers. The daemon now keeps those to its own log (see
//! `report_failed_builds` in `ignite_daemon`), and the tickets for a tip or a train that waits
//! too long cover a machine that never recovers.
//!
//! A hung command waits [`SETTLE_SECONDS`] too. Workers claimed three `Command hangs: oracle`
//! tickets in a row and closed each with nothing to do: all three reported a hang at one commit,
//! from tip verification that was still running on it, and were filed 40 to 100 minutes after a
//! landing (made under another ticket, so its signature did not match) had given each Forge
//! scenario its own deadline. Each run's output lists different leftover processes, so each
//! report had a new signature and filed a new ticket. The alert was right about that commit and
//! wrong about the tree. A hang that is still there makes the next tip's run hang too, which
//! keeps its checks without a result, so the ticket stays open past the wait and is offered then;
//! one that a later landing fixed lets the next tip report the checks, and
//! [`crate::upkeep::clearing`] closes the ticket before a worker sees it. The other incomplete
//! causes can be worked as soon as their tickets are open.
//!
//! A check of a machine-relative family that is listed without a calibration digest is
//! refused (`NO_CALIBRATION_DIGEST`). An older daemon reported that refusal as an invalid manifest
//! entry, and workers closed three such tickets in a row (`counts`, `client-frame-counts`,
//! `client-startup-counts`, all from one machine) with nothing to change: the family's listing
//! prints no digest when it cannot measure the machine at that moment, such as when its benchmark
//! guest is not running, and the next listing printed one. The alert was wrong, not the workers.
//! Such a report is now read as `Unreported`, so its ticket waits [`SETTLE_SECONDS`] and closes
//! when the checks report again, like any other cause that is often gone by the next tip.
//!
//! A ticket is pinned only as far as its cause is. A command that says it cannot run on a machine,
//! and a hung command, whose leftover processes are on the machine that ended it, are facts about
//! that machine, so their tickets take `machine:<host>` and the check's operating system. Checks
//! left unreported take only the operating system, when the report names one: that is where the
//! output came from, and nothing says the cause belongs to the one machine that saw it. A report
//! names a system only for a family whose results are kept per system; a portable family's report
//! names none, so its ticket has no pin. A failed build, an invalid manifest entry and checks a
//! family did not list are facts about the commit, so their tickets have neither pin.
//! Before, every ticket took both: a `client-interface` family that did not list some checks,
//! which macOS and Linux workers could both fix, was pinned to one Mac while that Mac was over its
//! limit of build tickets, and no other worker could take it.
//!
//! A cause that lasts past that wait is usually real, even when a worker cannot reproduce it.
//! An `oracle` ticket for 96 checks, whose output named scenarios the exporter could not write,
//! was closed as "the engine's process ended early, not reproduced". At the same commit, a
//! ticket for 20 more of those checks led to a fix in the exporter. There the alert was right
//! and the worker was wrong, so such tickets are still filed and offered after the wait.
//!
//! A report from a tip that was first seen before a landing closed the cause's ticket comes from
//! a commit that cannot contain that landing's fix, so it neither reopens the ticket nor files a
//! new one. Tip verification can still be running on such a commit minutes after the fix lands:
//! a `client-startup-counts` ticket closed by a landing that installed a missing library in the
//! benchmark guest was reopened 13 minutes later by a report from the tip before that landing,
//! and the next worker found the fix already in place and closed it with nothing to do.
//!
//! As a second guard, one run (one family's command, on one machine, at one commit) files at
//! most [`ROUND_LIMIT`] tickets. Each cause past that is a comment on one more ticket, which says
//! how many causes were left out and lists them.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use ignite_core::ids::CheckName;
use ignite_core::pins::machine_label;
use ignite_core::protocol::hub::{IncompleteReason, IncompleteReport, NO_CALIBRATION_DIGEST};
use ignite_core::protocol::tickets::{TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::VERDICT_BOUND_HOURS;
use ignite_store::Result;
use ignite_store::hub::tips;

use super::super::clearing_kinds::BUILD_FAILED_CATEGORY;
use super::super::filing::{self, Author, Filed, Filing};
use super::super::regressions::OUTPUT_LINES;
use super::super::signature::Signature;
use super::super::{parse_time, tail};

/// How many tickets one run may file for its incomplete checks before the rest of its causes go
/// on a single ticket.
pub const ROUND_LIMIT: usize = 5;

/// How many of a cause's checks its ticket names.
const LISTED: usize = ignite_core::protocol::hub::INCOMPLETE_LISTED;

/// How long a new ticket for checks left unreported, or for a hung command, waits before a worker
/// may claim it: the
/// hour after which a waiting tip counts as stuck, which gives a later tip time to verify the
/// same checks.
pub const SETTLE_SECONDS: f64 = super::TIP_WAIT_SECONDS;

/// The label on every ticket for incomplete checks.
const LABEL: &str = "incomplete";

/// The text a daemon puts on a check that a failed build kept from running.
const BUILD_FAILED: &str = "a build it needs failed";

/// The words before the message of a check whose inputs cannot be resolved.
const UNRESOLVED: &str = " cannot be resolved: ";

/// One cause of incomplete checks, as its ticket states it.
struct Cause {
    title: String,
    /// The ticket's first sentence: what left the checks without a result.
    why: String,
    signature: Signature,
}

/// Files the ticket for one cause of incomplete checks, or adds the sighting to its open ticket.
pub fn incomplete(
    conn: &mut Connection,
    author: Author,
    report: &IncompleteReport,
    now: Timestamp,
) -> Result<Filed> {
    let family = report.check.family();
    let checks = checks_of(report);
    let cause = cause(report, &checks);
    if let Some(ticket) = predates_fix(conn, &cause.signature, report.commit.as_str())? {
        return Ok(Filed {
            ticket,
            change: filing::Change::Unchanged,
        });
    }
    let reason = reason(report);
    let settle = match reason {
        IncompleteReason::Unreported if !report.holds_tip && report.attempts > 1 => {
            Some(now.plus_seconds(VERDICT_BOUND_HOURS * 3600.0))
        }
        IncompleteReason::Unreported | IncompleteReason::Hung => {
            Some(now.plus_seconds(SETTLE_SECONDS))
        }
        _ => None,
    };
    let (host_pin, os_pin) = pins(reason);
    let labels: Vec<String> = [LABEL.to_owned(), format!("check:{family}")]
        .into_iter()
        .chain(host_pin.then(|| machine_label(&report.host)))
        .collect();
    let evidence = format!("{}@{}", report.commit, report.machine);
    // The checks this cause holds back: once each has a result again, the cause has cleared
    // (see `clearing`).
    let held: Vec<&str> = checks.iter().map(|check| check.as_str()).collect();
    let metadata = BTreeMap::from([(filing::CHECKS_KEY.to_owned(), Value::from(held))]);
    let fields = |title: String, body: String| TicketFields {
        title: Some(title),
        body: Some(body),
        ticket_type: Some(TicketType::Bug),
        priority: Some(1),
        labels: Some(labels.clone()),
        metadata: Some(metadata.clone()),
        needs_os: Some(report.platform.filter(|_| os_pin)),
        defer_until: settle.map(Some),
        ..TicketFields::default()
    };
    let round_labels = [LABEL, labels[1].as_str()];
    let full = filing::open_ticket(conn, &cause.signature)?.is_none()
        && filing::sighted(conn, &round_labels, &evidence)? >= ROUND_LIMIT;
    let filing = if full {
        overflow(report, &cause, &checks, fields, !host_pin)
    } else {
        Filing {
            evidence,
            fields: fields(cause.title.clone(), body(report, &cause, &checks)),
            signature: cause.signature,
            deps: Vec::new(),
            released: false,
            person: false,
            any_machine: !host_pin,
        }
    };
    let filing = if report.holds_tip {
        let tip = report.commit.as_str();
        tips::seen(conn, tip, now)?;
        filing.holding_tip(tip)
    } else {
        filing
    };
    filing::file(conn, author, &filing, now)
}

/// The ticket a landing closed for this cause, when the report's commit was first seen as a tip
/// before that landing and so cannot hold its fix (see the module comment). Only the newest
/// ticket with the signature counts, since that is the one a report would reopen, and only while
/// no ticket with it is open. A commit the hub never saw as a tip proves nothing, so its report
/// is filed as usual.
fn predates_fix(conn: &Connection, signature: &Signature, commit: &str) -> Result<Option<String>> {
    let newest: Option<(String, String, Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT t.id, t.status, t.landed_at, (SELECT seen FROM tips WHERE commit_sha = ?2)
             FROM tickets t WHERE json_extract(t.metadata, '$.ignite_signature') = ?1
             ORDER BY t.created_at DESC, t.id DESC LIMIT 1",
            params![signature.key(), commit],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((id, status, Some(landed), Some(seen))) = newest else {
        return Ok(None);
    };
    let before = parse_time(&seen)? < parse_time(&landed)?;
    Ok((status == "closed" && before).then_some(id))
}

/// The filing of a cause past [`ROUND_LIMIT`]: a comment on the run's one ticket for the causes
/// left out, whose sightings are those causes.
fn overflow(
    report: &IncompleteReport,
    cause: &Cause,
    checks: &[&CheckName],
    fields: impl Fn(String, String) -> TicketFields,
    any_machine: bool,
) -> Filing {
    let family = report.check.family();
    let run = format!("{family}@{}@{}", report.commit, report.machine);
    let body = format!(
        "One run of {family} on machine {} ({}) at commit {} found more causes of incomplete \
         checks than the hub files tickets for ({ROUND_LIMIT}). It filed those and leaves the \
         rest to this ticket, whose comments list each cause left out.\n\n\
         left out: {}\n\n{}",
        report.host,
        report.machine,
        report.commit,
        cause.title,
        body(report, cause, checks)
    );
    Filing {
        signature: Signature::of_subject(&run, "incomplete-overflow"),
        evidence: cause.signature.key(),
        fields: fields(
            format!("Too many causes of incomplete checks: {family}"),
            body,
        ),
        deps: Vec::new(),
        released: false,
        person: false,
        any_machine,
    }
}

/// Whether a cause's ticket is pinned to the reporting machine and to the check's operating
/// system (see the module comment).
fn pins(reason: IncompleteReason) -> (bool, bool) {
    match reason {
        IncompleteReason::CannotRun | IncompleteReason::Hung => (true, true),
        IncompleteReason::Unreported => (false, true),
        IncompleteReason::BuildFailed
        | IncompleteReason::InvalidEntry
        | IncompleteReason::NotListed => (false, false),
    }
}

/// The checks a report holds back: its list, or its one check.
fn checks_of(report: &IncompleteReport) -> Vec<&CheckName> {
    if report.checks.is_empty() {
        vec![&report.check]
    } else {
        report.checks.iter().collect()
    }
}

/// How many checks the cause holds back.
fn count(report: &IncompleteReport, checks: &[&CheckName]) -> usize {
    usize::try_from(report.count)
        .unwrap_or(usize::MAX)
        .max(checks.len())
}

/// The reason a report gives, or for an older daemon's report the one its output shows: it sent
/// a failed build and an invalid entry as `Unreported`, and a check listed without a calibration
/// digest as `InvalidEntry`.
fn reason(report: &IncompleteReport) -> IncompleteReason {
    match report.reason {
        IncompleteReason::InvalidEntry if report.output.contains(NO_CALIBRATION_DIGEST) => {
            IncompleteReason::Unreported
        }
        IncompleteReason::Unreported
            if report.output.contains(BUILD_FAILED)
                || report.check.as_str().ends_with(":build") =>
        {
            IncompleteReason::BuildFailed
        }
        IncompleteReason::Unreported if report.output.contains(UNRESOLVED) => {
            IncompleteReason::InvalidEntry
        }
        reason => reason,
    }
}

/// `text` with each check's name replaced, so that reports of two checks with one cause read
/// the same.
fn without_names(text: &str, checks: &[&CheckName]) -> String {
    checks.iter().fold(text.to_owned(), |text, check| {
        text.replace(check.as_str(), "<check>")
    })
}

fn cause(report: &IncompleteReport, checks: &[&CheckName]) -> Cause {
    let family = report.check.family();
    let platform = report.platform.map_or("", |os| os.as_str());
    let count = count(report, checks);
    let these = if count == 1 {
        "1 check".to_owned()
    } else {
        format!("{count} checks")
    };
    let output = without_names(&report.output, checks);
    let host = report.host.as_str();
    match reason(report) {
        IncompleteReason::BuildFailed => {
            let product = report
                .product
                .clone()
                .or_else(|| named_product(&report.output))
                .unwrap_or_else(|| format!("a product of {family}"));
            Cause {
                title: format!("Build fails: {product}"),
                why: format!(
                    "The build of {product} failed or was refused, so {these} that need it did \
                     not run."
                ),
                signature: Signature {
                    platform: platform.to_owned(),
                    ..Signature::of_subject(&product, BUILD_FAILED_CATEGORY)
                },
            }
        }
        IncompleteReason::InvalidEntry => {
            let message = output
                .split_once(UNRESOLVED)
                .map_or(output.as_str(), |(_, message)| message)
                .trim()
                .to_owned();
            Cause {
                title: format!("Manifest entry is invalid: {family}"),
                why: format!(
                    "The manifest entry of {family} is invalid, so {these} of it cannot be keyed \
                     or run: {message}"
                ),
                signature: Signature::of_output(family, "invalid-entry", platform, &message, host),
            }
        }
        IncompleteReason::Unreported => Cause {
            title: format!("Checks stay incomplete: {family}"),
            why: if report.attempts > 1 {
                format!(
                    "The command of {family} ended without reporting {these} in each of {} \
                     attempts.",
                    report.attempts
                )
            } else {
                format!(
                    "Tip verification has no result for {these} of {family}; the output says why."
                )
            },
            signature: Signature::of_output(family, "incomplete", platform, &output, host),
        },
        IncompleteReason::CannotRun => Cause {
            title: format!("Checks cannot run on {host}: {family}"),
            why: format!(
                "The command of {family} said it cannot run on {host}, so {these} are not run \
                 there again."
            ),
            signature: Signature::of_output(family, "cannot-run", platform, &output, host),
        },
        IncompleteReason::Hung => Cause {
            title: format!("Command hangs: {family}"),
            why: format!(
                "The command of {family} ran past its hang limit and was ended with everything \
                 it started, leaving {these} without a result. It is not run again, because a \
                 hung command hangs again; the output lists the processes it left."
            ),
            signature: Signature::of_output(family, "hung", platform, &output, host),
        },
        IncompleteReason::NotListed => Cause {
            title: format!("Checks not listed by {family}"),
            why: format!("The family {family} listed cleanly on {host}, but did not list {these}."),
            signature: Signature::of_output(family, "not-listed", platform, &output, host),
        },
    }
}

/// The product a report's output names, as tip verification words it: "The build of <product>
/// failed".
fn named_product(output: &str) -> Option<String> {
    let rest = output.split_once("The build of ")?.1;
    let product = rest.split_once(" failed")?.0.trim();
    (!product.is_empty()).then(|| product.to_owned())
}

fn body(report: &IncompleteReport, cause: &Cause, checks: &[&CheckName]) -> String {
    let count = count(report, checks);
    let mut listed: Vec<&str> = checks.iter().take(LISTED).map(|c| c.as_str()).collect();
    let more = count.saturating_sub(listed.len());
    let more_line = format!("and {more} more");
    if more > 0 {
        listed.push(&more_line);
    }
    format!(
        "{}\nmachine {} ({}), commit {}\n\
         A landing or a tip that needs these checks waits for them.\n\n\
         checks ({count}):\n- {}\n\n\
         output (last {OUTPUT_LINES} lines):\n{}",
        cause.why,
        report.host,
        report.machine,
        report.commit,
        listed.join("\n- "),
        tail(&report.output, OUTPUT_LINES)
    )
}

#[cfg(test)]
#[path = "stuck_incomplete_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "stuck_incomplete_hung_tests.rs"]
mod hung_tests;
