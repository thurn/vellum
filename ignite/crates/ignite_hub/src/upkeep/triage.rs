//! The per-family triage tickets that own switched-off checks.
//!
//! A switched-off check runs in no tip round, so nothing can fail it to file a ticket about it:
//! unless a ticket owns it, it stays off for good. On 2026-12-17, 530 checks were off and none
//! had an open ticket. Upkeep had filed one restore ticket per family and platform, and per
//! release train, so a busy day filed dozens of small tickets, and each closed while its checks
//! stayed off. Hand switch-offs never got a ticket at all.
//!
//! Now every switched-off check that no other open ticket owns joins one open ticket of its
//! family, titled "Triage switched-off <family> checks" and labelled `check:<family>` and
//! `tier:light`, whoever switched it off: upkeep, a candidate, a release train or a person
//! with `ignite flaky off`. A ticket holds at most [`LIMIT`] checks, and a second one opens for
//! the rest. An open ticket with that title prefix and the family's label is adopted, so a
//! triage ticket filed by hand for several families is not duplicated.
//!
//! Each switched-off check is held as an open regression on the ticket, so the ticket cannot
//! close while one of them is still off (`dispatch_closing::unproven_off_checks`). The weekly
//! deletion batch adds its proposals to the same tickets as candidates to retire, in
//! `deletion_batch`, which `ignite flaky deletions <ticket>` reads. The ticket's text names no
//! hub command such as `ignite flaky`, which would keep dispatch from offering it to the cloud.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::json;

use ignite_core::manifest::Platforms;
use ignite_core::protocol::hub::CheckState;
use ignite_core::protocol::tickets::{
    BatchRequest, Operation, Status, Ticket, TicketFields, TicketType,
};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{check_state, ticket_operations, tickets, tips};
use ignite_store::{Result, StoreError};

use crate::routes::dispatch::{SAVED_BRANCH, family_platforms};

use super::filing::{HUB_LABEL, UPKEEP};
use super::freeze_holds::{HOLD_TICKET, TICKET_HOLD_LASTS_S};
use super::regressions::ADDED_KEY;

/// The most checks one triage ticket holds: switched-off checks plus unsettled retire
/// candidates from the weekly deletion batch.
pub(crate) const LIMIT: usize = 100;

/// The start of every triage ticket's title, which is how an open one is found.
pub(crate) const TITLE_PREFIX: &str = "Triage switched-off ";

/// One switched-off check to hold on a triage ticket.
pub(crate) struct Member {
    pub(crate) name: String,
    /// Whether the check has a row in `regressions`, which the hold updates instead of
    /// inserting.
    pub(crate) had_regression: bool,
    /// One line about the check for the ticket: who switched it off and why.
    pub(crate) line: String,
}

/// Hold `members`, all checks of `family`, on its open triage tickets, opening one when none
/// has room. `why` opens the comment or the new ticket's body. `first_bad` is recorded as the
/// first bad and last good commit of a new regression row. Returns the tickets this filed.
pub(crate) fn hold(
    tx: &mut Transaction<'_>,
    family: &str,
    members: &[Member],
    first_bad: &str,
    why: &str,
    now: Timestamp,
) -> Result<Vec<String>> {
    let mut filed = Vec::new();
    let mut rest = members;
    while !rest.is_empty() {
        let (ticket, room, created) = with_room(tx, family, why, now)?;
        let (taken, left) = rest.split_at(room.min(rest.len()));
        rest = left;
        if let Some(id) = created {
            filed.push(id);
        }
        for member in taken {
            // A recorded failure's platform is kept. NULL, from a legacy row, would let
            // verification infer one from the ticket, which holds every platform's checks, so
            // it becomes '', a portable check.
            if member.had_regression {
                tx.execute(
                    "UPDATE regressions SET ticket = ?1, state = ?2, platform = coalesce(platform, '')
                     WHERE check_name = ?3",
                    params![ticket, tips::REOPENED, member.name],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO regressions
                       (check_name, ticket, first_bad, last_good, platform, state)
                     VALUES (?1, ?2, ?3, ?3, '', ?4)",
                    params![member.name, ticket, first_bad, tips::OPEN],
                )?;
            }
        }
        let mut text = format!("{why}\n");
        for member in taken {
            let _ = write!(text, "\n- `{}`: {}", member.name, member.line);
        }
        comment(tx, &ticket, &text, now)?;
    }
    Ok(filed)
}

/// Add the weekly deletion batch's proposals for `family` (check name to reason) to its triage
/// tickets as candidates to retire. Returns the tickets this filed.
pub(crate) fn propose_retirements(
    tx: &mut Transaction<'_>,
    family: &str,
    batch: &BTreeMap<String, String>,
    now: Timestamp,
) -> Result<Vec<String>> {
    let why = "The weekly deletion batch proposes retiring these checks. Retire each with \
               `--retire-check` unless you can name a product bug it catches and show it fail \
               on that bug. Preserve every card's last behavioral test and all protected checks.";
    let mut filed = Vec::new();
    let proposals: Vec<(&String, &String)> = batch.iter().collect();
    let mut rest = proposals.as_slice();
    while !rest.is_empty() {
        let (ticket, room, created) = with_room(tx, family, why, now)?;
        let (taken, left) = rest.split_at(room.min(rest.len()));
        rest = left;
        if let Some(id) = created {
            filed.push(id);
        }
        let mut text = format!("{why}\n");
        for (check, reason) in taken {
            tx.execute(
                "INSERT OR IGNORE INTO deletion_batch(ticket, check_name, reason)
                 VALUES (?1, ?2, ?3)",
                params![ticket, check, reason],
            )?;
            let _ = write!(text, "\n- `{check}`: {reason}.");
        }
        comment(tx, &ticket, &text, now)?;
    }
    Ok(filed)
}

/// An open triage ticket of `family` with room for more checks, how much room, and its ID again
/// when this opened it. A ticket whose landing is under way takes none: its gate has already
/// chosen the checks it runs, and the ticket could not close with another one still off.
fn with_room(
    tx: &mut Transaction<'_>,
    family: &str,
    why: &str,
    now: Timestamp,
) -> Result<(String, usize, Option<String>)> {
    for ticket in open_tickets(tx, family)? {
        let held = held(tx, &ticket)?;
        if held < LIMIT && !ticket_operations::landing(tx, &ticket, now)? {
            return Ok((ticket, LIMIT - held, None));
        }
    }
    let id = open(tx, family, why, now)?;
    Ok((id.clone(), LIMIT, Some(id)))
}

/// The open triage tickets that name `family` in a `check:` label, oldest first.
pub(crate) fn open_tickets(tx: &Transaction<'_>, family: &str) -> Result<Vec<String>> {
    let mut select = tx.prepare(
        "SELECT id FROM tickets
         WHERE status != 'closed' AND substr(title, 1, length(?1)) = ?1
           AND EXISTS (SELECT 1 FROM json_each(labels) WHERE value = ?2)
         ORDER BY created_at ASC, id ASC",
    )?;
    let ids = select
        .query_map(params![TITLE_PREFIX, format!("check:{family}")], |row| {
            row.get(0)
        })?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(ids)
}

/// How many checks `ticket` holds: its active regressions and its unsettled retire candidates.
pub(crate) fn held(tx: &Transaction<'_>, ticket: &str) -> Result<usize> {
    let count: i64 = tx.query_row(
        "SELECT (SELECT count(*) FROM regressions WHERE ticket = ?1 AND state IN (?2, ?3))
              + (SELECT count(*) FROM deletion_batch WHERE ticket = ?1 AND settled IS NULL)",
        params![ticket, tips::OPEN, tips::REOPENED],
        |row| row.get(0),
    )?;
    Ok(usize::try_from(count).unwrap_or(usize::MAX))
}

/// The body of every triage ticket: what its worker does with each check, in order.
pub(crate) const ORDER: &str = "Every check this ticket holds is switched off, so no tip \
round runs it and nothing else will ever repair or remove it. Settle each one, in this order:\n\n\
1. **Retire it** with `ignite land --retire-check <check>` by default: delete the check (or \
retire the stale name if no listing of its family contains it) unless you can name a concrete \
product bug it catches and show why it is worth keeping. Always preserve a card's last behavioral \
test and all protected checks. `ignite why <check>` prints its record.\n\
2. **Fix the product** if its failure is a real product bug.\n\
3. **Rewrite it** to be faster or deterministic only if it catches a concrete product bug worth \
its cost and cannot be retired.\n\n\
Run `ignite land` to verify the checks. If the fix already reached staging, the same command \
runs the gate there without a new commit. After it restores the checks, run `ignite close`. The \
ticket cannot close while one of its checks is still off. The comments below name each check, \
who switched it off and why, and each check the weekly deletion batch proposes to retire.";

fn open(tx: &mut Transaction<'_>, family: &str, why: &str, now: Timestamp) -> Result<String> {
    let needs_os = family_platforms(tx)?.get(family).and_then(Platforms::only);
    let mut metadata = BTreeMap::new();
    metadata.insert(ADDED_KEY.to_owned(), json!(now.to_string()));
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Create {
            fields: TicketFields {
                title: Some(format!("{TITLE_PREFIX}{family} checks")),
                status: Some(Status::Open),
                body: Some(format!(
                    "{ORDER}\n\nThe first checks arrived because: {why}"
                )),
                ticket_type: Some(TicketType::Chore),
                priority: Some(2),
                // `hub` lets dispatch offer it whether or not an epic is active.
                labels: Some(vec![
                    format!("check:{family}"),
                    "tier:light".to_owned(),
                    HUB_LABEL.to_owned(),
                ]),
                metadata: Some(metadata),
                needs_os: Some(needs_os),
                fallback: Some(true),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key: None,
        }],
    };
    apply(tx, &request, now)?
        .into_iter()
        .next()
        .ok_or_else(|| StoreError::Invalid("creating a triage ticket returned no id".into()))
}

fn comment(tx: &mut Transaction<'_>, ticket: &str, text: &str, now: Timestamp) -> Result<()> {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![
            Operation::Update {
                id: ticket.to_owned(),
                set: None,
                add_labels: Vec::new(),
                remove_labels: Vec::new(),
                set_meta: BTreeMap::from([(ADDED_KEY.to_owned(), json!(now.to_string()))]),
                unset_meta: Vec::new(),
            },
            Operation::Comment {
                id: ticket.to_owned(),
                text: text.to_owned(),
            },
        ],
    };
    apply(tx, &request, now).map(|_| ())
}

fn apply(tx: &mut Transaction<'_>, request: &BatchRequest, now: Timestamp) -> Result<Vec<String>> {
    match batch::apply_in(tx, request, UPKEEP.actor, UPKEEP.machine, now)? {
        BatchOutcome::Applied(reply) => Ok(reply
            .results
            .into_iter()
            .map(|result| result.id.to_string())
            .collect()),
        BatchOutcome::Conflict(conflict) => Err(StoreError::Rejected(format!(
            "updating a triage ticket conflicted at operation {}",
            conflict.failed
        ))),
    }
}

/// The ticket that holds `check` as an active regression, if it is open.
pub(crate) fn holder(tx: &Transaction<'_>, check: &str) -> Result<Option<String>> {
    Ok(tx
        .query_row(
            "SELECT r.ticket FROM regressions r JOIN tickets t ON t.id = r.ticket
             WHERE r.check_name = ?1 AND r.state IN (?2, ?3) AND t.status != 'closed'",
            params![check, tips::OPEN, tips::REOPENED],
            |row| row.get(0),
        )
        .optional()?)
}

/// Whether `check` has a verified restoration owner: either it is not currently switched off, or an
/// open triage ticket holds it as an active regression.
pub(crate) fn handoff_verified(tx: &Transaction<'_>, check: &str) -> Result<bool> {
    Ok(check_state::state(tx, check)? != Some(CheckState::Off) || holder(tx, check)?.is_some())
}

/// A short note naming any saved fix branch or landed commits recorded on `ticket`.
pub(crate) fn owner_work_note(ticket: &Ticket) -> String {
    let mut parts = Vec::new();
    if let Some(branch) = ticket
        .metadata
        .get(SAVED_BRANCH)
        .and_then(serde_json::Value::as_str)
        .filter(|branch| !branch.is_empty())
    {
        parts.push(format!("Saved fix on `{branch}`."));
    }
    if let Some(landed) = ticket
        .landed
        .as_ref()
        .filter(|work| !work.commits.is_empty())
    {
        let commits = landed
            .commits
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(format!("Landed repair commit(s): {commits}."));
    }
    parts.join(" ")
}

/// Sequence `ticket` behind an actively claimed repair `owner` so dispatch does not start a
/// concurrent duplicate patch while `owner`'s worker is still active.
pub(crate) fn defer_for_owner(
    tx: &mut Transaction<'_>,
    ticket: &str,
    owner: &Ticket,
    now: Timestamp,
) -> Result<()> {
    let Some(triage) = tickets::load(tx, ticket)? else {
        return Ok(());
    };
    if triage.status == Status::Closed {
        return Ok(());
    }
    let owner_id = owner.id.as_str();
    let work = owner_work_note(owner);
    if triage.status == Status::Open {
        if triage
            .metadata
            .get(HOLD_TICKET)
            .and_then(serde_json::Value::as_str)
            == Some(owner_id)
            && triage.defer_until.is_some_and(|until| until > now)
        {
            return Ok(());
        }
        let until = now.plus_seconds(TICKET_HOLD_LASTS_S);
        let defer_until = triage
            .defer_until
            .filter(|existing| *existing > until)
            .unwrap_or(until);
        let mut text = format!(
            "Repair ticket {owner_id} is actively claimed, so this triage ticket waits until \
             {owner_id} finishes to avoid a concurrent duplicate patch. Reuse {owner_id}'s saved \
             fix or propagated receipt once it finishes."
        );
        if !work.is_empty() {
            let _ = write!(text, " {work}");
        }
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![
                Operation::Update {
                    id: ticket.to_owned(),
                    set: Some(TicketFields {
                        defer_until: Some(Some(defer_until)),
                        ..TicketFields::default()
                    }),
                    add_labels: Vec::new(),
                    remove_labels: Vec::new(),
                    set_meta: BTreeMap::from([(HOLD_TICKET.to_owned(), json!(owner_id))]),
                    unset_meta: Vec::new(),
                },
                Operation::Comment {
                    id: ticket.to_owned(),
                    text,
                },
            ],
        };
        apply(tx, &request, now)?;
    } else {
        let mut text = format!(
            "Repair ticket {owner_id} is still actively claimed for checks handed off here; \
             check {owner_id}'s saved fix or propagated receipt to avoid a duplicate patch."
        );
        if !work.is_empty() {
            let _ = write!(text, " {work}");
        }
        comment(tx, ticket, &text, now)?;
    }
    Ok(())
}

/// Release any open triage ticket waiting on `owner` via [`HOLD_TICKET`] once `owner` closes,
/// pointing it to any saved fix or landed commit recorded on `owner`.
pub(crate) fn release_owner_holds(
    tx: &mut Transaction<'_>,
    owner: &Ticket,
    now: Timestamp,
) -> Result<()> {
    let ids: Vec<String> = {
        let mut select = tx.prepare(
            "SELECT id FROM tickets
             WHERE status = 'open' AND json_extract(metadata, '$.hold_ticket') = ?1
             ORDER BY id",
        )?;
        select
            .query_map([owner.id.as_str()], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?
    };
    if ids.is_empty() {
        return Ok(());
    }
    let work = owner_work_note(owner);
    let mut ops = Vec::new();
    for id in ids {
        let Some(ticket) = tickets::load(tx, &id)? else {
            continue;
        };
        let clear = ticket.defer_until.is_some_and(|until| until >= now);
        let mut text = format!(
            "{} closed after its switched-off checks handed off to triage, so this ticket is \
             offered now.",
            owner.id
        );
        if work.is_empty() {
            text.push_str(
                " Check that ticket for any saved fix or propagated receipt before writing a new \
                 patch.",
            );
        } else {
            let _ = write!(text, " {work}");
        }
        ops.push(Operation::Comment {
            id: id.clone(),
            text,
        });
        ops.push(Operation::Update {
            id,
            set: Some(TicketFields {
                defer_until: clear.then_some(None),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::default(),
            unset_meta: vec![HOLD_TICKET.to_owned()],
        });
    }
    if ops.is_empty() {
        return Ok(());
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    apply(tx, &request, now)?;
    Ok(())
}
