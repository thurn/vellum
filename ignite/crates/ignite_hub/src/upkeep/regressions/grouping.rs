//! Which regression ticket a newly failing check goes on.
//!
//! One bad landing often fails several checks. When each had a ticket and a worker of its own,
//! most of those workers closed theirs as fixed by another, so failures are grouped. In order,
//! a check goes to:
//!
//! 1. An open ticket that holds a check from the same landing: the same first bad commit, or
//!    the same culprit ticket.
//! 2. A ticket of its own while fewer than [`OPEN_TICKETS`] are open, so that each landing's fix
//!    lands on its own.
//! 3. An open ticket with a failing check of the same family.
//! 4. An open ticket that nobody holds.
//! 5. The one ticket beyond the limit ([`OVERFLOW_KEY`](automatic::OVERFLOW_KEY)), which is
//!    filed for the first such failure and takes all the later ones, even once a worker holds it.
//!
//! So a ticket that a worker holds gets a new check only when the two plausibly share a cause,
//! or when it is the ticket beyond the limit. On 2026-12-23 a ticket for Python checks, held for
//! seven hours, was given 45 failures of five other families in 20 seconds, and could not land
//! until all of them passed.
//!
//! Those failures all named the same first bad commit, because it was only the tip at which they
//! were found: no culprit search had run. Such a commit is no evidence of a shared cause, so it
//! does not add a check to a held ticket ([`names_cause`]).
//!
//! A ticket whose landing is under way takes no check at all. If that is the ticket beyond the
//! limit, the next failure that fits nowhere else files its successor.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;

use ignite_core::config::Os;
use ignite_core::protocol::hub::{FoundBy, RegressionReport};
use ignite_core::protocol::tickets::{Status, Ticket, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_store::Result;
use ignite_store::hub::batch::automatic;
use ignite_store::hub::{ticket_operations, tickets, tips};

use super::OPEN_TICKETS;

/// Where a newly failing check goes.
pub(super) enum Choice {
    /// Onto this open ticket.
    Join(Box<Ticket>),
    /// Onto a ticket of its own, new or reopened. `overflow` when it is the one beyond the limit.
    Own { overflow: bool },
}

/// Why a check may join a ticket, weakest first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    Overflow,
    Unheld,
    Family,
    SameLanding,
}

/// What the checks on one open ticket say about its cause.
#[derive(Default)]
struct Group {
    checks: usize,
    first_bad: BTreeSet<String>,
    culprits: BTreeSet<String>,
    /// The families of the checks that still fail.
    families: BTreeSet<String>,
}

/// Chooses the ticket for the check in `report`. Among tickets that fit equally well, one that
/// nobody holds comes first, then one that needs the same operating system, then the one with
/// the fewest checks, then the first by ID.
pub(super) fn choose(
    conn: &Connection,
    report: &RegressionReport,
    repair_os: Option<Os>,
    now: Timestamp,
) -> Result<Choice> {
    let full = automatic::open_regression_tickets(conn)? >= OPEN_TICKETS;
    let overflow = automatic::overflow_ticket(conn, now)?;
    let mut best = None;
    for (id, group) in groups(conn)? {
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        // An epic can hold a check that was moved onto it before moves refused epics. No
        // worker can claim it, so a check added to it would wait with nobody to fix it.
        if matches!(ticket.ticket_type, TicketType::Epic | TicketType::Milestone)
            || ticket_operations::landing(conn, &id, now)?
        {
            continue;
        }
        let held = ticket.status == Status::InProgress;
        let fit = if group.same_landing(report) && (!held || names_cause(report)) {
            Fit::SameLanding
        } else if !full {
            continue;
        } else if group.families.contains(report.check.family()) {
            Fit::Family
        } else if !held {
            Fit::Unheld
        } else if overflow.as_deref() == Some(id.as_str()) {
            Fit::Overflow
        } else {
            continue;
        };
        let rank = (
            fit,
            !held,
            ticket.needs_os == repair_os,
            Reverse(group.checks),
        );
        if best.as_ref().is_none_or(|(top, _)| rank > *top) {
            best = Some((rank, ticket));
        }
    }
    Ok(best.map_or(Choice::Own { overflow: full }, |(_, ticket)| {
        Choice::Join(Box::new(ticket))
    }))
}

impl Group {
    fn same_landing(&self, report: &RegressionReport) -> bool {
        self.first_bad.contains(report.first_bad.as_str())
            || report
                .caused_by
                .as_ref()
                .is_some_and(|culprit| self.culprits.contains(culprit.as_str()))
    }
}

/// Whether the first bad commit of `report` comes from a culprit search. Without one it is the
/// tip at which the check was found failing, which every other failure at that tip names too.
fn names_cause(report: &RegressionReport) -> bool {
    if report.caused_by.is_some() {
        return true;
    }
    match &report.search {
        Some(CulpritSearch::NotRun { .. } | CulpritSearch::EndedEarly { candidates: 0, .. }) => {
            false
        }
        Some(_) => true,
        // A landing files its failure first and searches afterwards.
        None => {
            report.found_by != FoundBy::Landing
                || report.detected_at.as_ref() != Some(&report.first_bad)
        }
    }
}

/// The checks of every open regression ticket, by ticket.
fn groups(conn: &Connection) -> Result<BTreeMap<String, Group>> {
    let mut select = conn.prepare(
        "SELECT r.ticket, r.check_name, r.first_bad, r.culprit_ticket, r.state
         FROM regressions r JOIN tickets t ON t.id = r.ticket
         WHERE t.status != 'closed'",
    )?;
    let mut rows = select.query([])?;
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let group = groups.entry(row.get(0)?).or_default();
        let check: String = row.get(1)?;
        let state: String = row.get(4)?;
        group.checks += 1;
        group.first_bad.insert(row.get(2)?);
        group.culprits.extend(row.get::<_, Option<String>>(3)?);
        if (state == tips::OPEN || state == tips::REOPENED)
            && let Some((family, _)) = check.split_once(':')
        {
            group.families.insert(family.to_owned());
        }
    }
    Ok(groups)
}
