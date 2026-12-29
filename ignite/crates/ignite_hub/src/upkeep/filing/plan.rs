//! What one filing writes, read from the hub as it stands.

use std::ops::ControlFlow::{self, Break, Continue};

use rusqlite::Connection;

use ignite_core::protocol::tickets::{BatchRequest, Precondition};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::feed;

use super::matches::{
    self, Match, exploration_matches, known, matching, saw_exploration, unclaimed_exploration,
};
use super::{
    Author, Change, Filed, Filing, closed_within, comment, create, new_blocked_tips, new_wait_scope,
};
use crate::upkeep::filing_loops;

/// The batch that files `filing`, fenced by the feed position it was read at, and what it does
/// to its ticket. Breaks with the ticket when there is nothing to write.
pub(super) fn plan(
    conn: &Connection,
    author: Author,
    filing: &Filing,
    now: Timestamp,
    origin: Option<&str>,
    fallback_open: impl Fn(&Connection) -> Result<Option<Match>>,
) -> Result<ControlFlow<Option<Filed>, (BatchRequest, Change)>> {
    let key = filing.signature.key();
    let family_label = (filing.signature.category == "found")
        .then(|| format!("found-by:{}", filing.signature.subject));
    let seq = feed::current(conn)?;
    let matches;
    let fallback;
    let live = if let Some(label) = &family_label {
        matches = exploration_matches(conn)?;
        if let Some(seen) = matches
            .iter()
            .find(|m| saw_exploration(m, &filing.evidence, &key))
        {
            return Ok(Break(Some(Filed {
                ticket: seen.id.clone(),
                change: Change::Unchanged,
            })));
        }
        let open = unclaimed_exploration(&matches, label);
        if let Some(full) = open.filter(|ticket| ticket.full()) {
            return Ok(Break(Some(Filed {
                ticket: full.id.clone(),
                change: Change::Full,
            })));
        }
        open
    } else {
        matches = matching(conn, &key)?;
        let live = matches.iter().find(|m| !m.closed);
        if let Some(seen) = known(&matches, live, filing) {
            return Ok(Break(Some(Filed {
                ticket: seen.id.clone(),
                change: Change::Unchanged,
            })));
        }
        if live.is_some() {
            live
        } else {
            fallback = fallback_open(conn)?;
            fallback.as_ref()
        }
    };
    let (ops, change) = match live {
        Some(open)
            if open.sightings.contains(&filing.evidence)
                && new_blocked_tips(open, filing).is_none()
                && new_wait_scope(open, filing).is_none() =>
        {
            let Some(update) = open.refresh_fleet_need(filing) else {
                return Ok(Break(Some(Filed {
                    ticket: open.id.clone(),
                    change: Change::Unchanged,
                })));
            };
            (vec![update], Change::Updated)
        }
        Some(open) => (
            comment(conn, open, filing, family_label.as_ref(), author, now)?,
            Change::Commented,
        ),
        None => match matches.first().filter(|m| m.closed) {
            Some(newest) if closed_within(newest, now) => (
                matches::reopen(conn, newest, filing, author, origin, now)?,
                Change::Reopened,
            ),
            previous => (
                vec![create(
                    filing,
                    &key,
                    author,
                    origin,
                    previous.map(|m| m.id.as_str()),
                    now,
                )],
                Change::Created,
            ),
        },
    };
    // A kind of ticket that keeps closing with no result gets no new ticket while its loop
    // ticket holds it back: the report is recorded on that ticket instead.
    let (ops, change) = match change {
        Change::Created | Change::Reopened => filing_loops::suppression(conn, filing, now)?
            .map_or((ops, change), |held| (held, Change::Updated)),
        _ => (ops, change),
    };
    let request = BatchRequest {
        preconditions: vec![Precondition::Seq { seq }],
        ops,
    };
    Ok(Continue((request, change)))
}
