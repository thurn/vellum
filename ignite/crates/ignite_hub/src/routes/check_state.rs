//! Switching a check on or off by hand: `POST /checks/state` (`ignite flaky on|off`), which needs
//! an authorized writer, and the read routes for `ignite flaky list` and
//! `ignite flaky evidence`.
//!
//! A switch records who made it, and comments on the check's flaky ticket if it has one, in the
//! same transaction as the change. A check switched off gets an owner in that transaction too:
//! the ticket the request names, else its family's triage ticket (`upkeep::triage`).

use rusqlite::{Connection, TransactionBehavior};
use serde_json::json;

use ignite_core::protocol::hub::{
    CheckState, CheckStateChange, CheckStateChanged, FlakyChecksReply, RenamedDrop, RenamedDropped,
};
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::time::Timestamp;
use ignite_store::StoreError;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{check_renames, check_state, checks, tickets, tips, train};

use super::{Request, Response};
use crate::upkeep::{orphaned_off, triage};

/// The response if this module owns the request's path.
pub fn handle(conn: &mut Connection, request: &Request, now: Timestamp) -> Option<Response> {
    let method = match request.path.as_str() {
        "/checks/flaky" | "/checks/flaky/evidence" => "GET",
        "/checks/state" | "/checks/drop-renamed" => "POST",
        _ => return None,
    };
    if request.method != method {
        return Some(failure(405, &format!("use {method} for {}", request.path)));
    }
    let reply = match request.path.as_str() {
        "/checks/flaky" => list(conn),
        "/checks/flaky/evidence" => evidence(conn, request),
        "/checks/drop-renamed" => drop_renamed(conn, request, now),
        _ => switch(conn, request, now),
    };
    Some(reply.unwrap_or_else(|response| response))
}

fn failure(status: u16, message: &str) -> Response {
    Response::json(status, &json!({ "error": message }))
}

fn store_failure(error: &StoreError) -> Response {
    failure(500, &error.to_string())
}

fn list(conn: &Connection) -> Result<Response, Response> {
    let checks = check_state::flaky_checks(conn).map_err(|e| store_failure(&e))?;
    let unowned = orphaned_off::unowned(conn)
        .map_err(|e| store_failure(&e))?
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    Ok(Response::json(
        200,
        &json!(FlakyChecksReply { checks, unowned }),
    ))
}

fn evidence(conn: &Connection, request: &Request) -> Result<Response, Response> {
    let ticket = request
        .param("ticket")
        .ok_or_else(|| failure(400, "name a ticket"))?;
    let ticket = tickets::resolve(conn, ticket)
        .map_err(|e| store_failure(&e))?
        .ok_or_else(|| failure(404, &format!("no ticket named {ticket}")))?;
    let reports = checks::filed_flakes(conn, ticket.as_str()).map_err(|e| store_failure(&e))?;
    Ok(Response::json(200, &json!(reports)))
}

fn word(state: CheckState) -> &'static str {
    match state {
        CheckState::On => "on",
        CheckState::Off => "off",
        CheckState::Uncached => "uncached",
    }
}

fn switch(conn: &mut Connection, request: &Request, now: Timestamp) -> Result<Response, Response> {
    let Some(writer) = request.writer.as_ref() else {
        return Err(failure(401, "writes need a registered machine's token"));
    };
    let change: CheckStateChange = serde_json::from_slice(&request.body)
        .map_err(|error| failure(400, &format!("bad request body: {error}")))?;
    if change.state == CheckState::Uncached {
        return Err(failure(
            400,
            "a check can be switched on or off; only an audit makes it uncached",
        ));
    }
    let check = change.check.as_str();
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| store_failure(&e.into()))?;
    let ticket = check_state::flaky_ticket(&tx, check).map_err(|e| store_failure(&e))?;
    let switch = check_state::Switch {
        check,
        state: change.state,
        actor: &writer.actor,
        machine: writer.machine.as_str(),
        note: &change.note,
        ticket: ticket.as_deref(),
        at: now,
    };
    let Some(previous) = check_state::switch(&tx, &switch).map_err(|e| store_failure(&e))? else {
        return Err(failure(404, &format!("no check named {check}")));
    };
    // A check switched off by hand also leaves the active train that lists it, so a train that
    // forces it as an earlier failure or a displaced witness stops running it.
    if change.state == CheckState::Off {
        let reason = format!(
            "{} switched {check} off by hand: {}",
            writer.actor,
            change.note.trim()
        );
        let ticket = ticket.as_deref().and_then(|id| id.parse().ok());
        train::switch_offs::by_hand(&tx, &change.check, ticket, &reason, now)
            .map_err(|e| store_failure(&e))?;
    }
    let recorded = if previous == change.state {
        None
    } else if let Some(ticket) = &ticket {
        comment(&mut tx, ticket, &switch, previous)?;
        Some(ticket.clone())
    } else {
        None
    };
    let owner = if change.state == CheckState::Off {
        own(&mut tx, &switch, change.ticket.as_deref())?
    } else {
        None
    };
    tx.commit().map_err(|e| store_failure(&e.into()))?;
    if change.state == CheckState::Off && previous != change.state {
        crate::upkeep::regressions::settle_after_change(conn, now);
    }
    Ok(Response::json(
        200,
        &json!(CheckStateChanged {
            check: change.check,
            previous,
            state: change.state,
            ticket: recorded,
            owner,
        }),
    ))
}

/// `POST /checks/drop-renamed`: drops the rows of checks that a rename left behind, and takes
/// them off the tickets that name them, in one transaction.
fn drop_renamed(
    conn: &mut Connection,
    request: &Request,
    now: Timestamp,
) -> Result<Response, Response> {
    let Some(writer) = request.writer.as_ref() else {
        return Err(failure(401, "writes need a registered machine's token"));
    };
    let body: RenamedDrop = serde_json::from_slice(&request.body)
        .map_err(|error| failure(400, &format!("bad request body: {error}")))?;
    if body.from.is_empty() || body.from == body.to {
        return Err(failure(
            400,
            "name an old prefix that differs from the new one",
        ));
    }
    let mut tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| store_failure(&e.into()))?;
    let pairs = check_renames::renamed(&tx, &body.from, &body.to).map_err(|e| store_failure(&e))?;
    ignite_store::hub::retirements::renamed(&tx, &pairs).map_err(|e| store_failure(&e))?;
    let dropped: Vec<String> = pairs.into_iter().map(|(old, _)| old).collect();
    let held = tickets::holding_checks(&tx, &dropped).map_err(|e| store_failure(&e))?;
    let mut ops = Vec::new();
    for ticket in &held {
        let kept: Vec<&String> = ticket
            .checks
            .iter()
            .filter(|check| !dropped.contains(check))
            .collect();
        ops.push(Operation::Update {
            id: ticket.id.clone(),
            set: None,
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: std::collections::BTreeMap::from([("ignite_checks".to_owned(), json!(kept))]),
            unset_meta: Vec::new(),
        });
        ops.push(Operation::Comment {
            id: ticket.id.clone(),
            text: format!(
                "{} dropped the checks {} from this ticket: they were renamed from `{}` to `{}`, \
                 so they can never get a result again.",
                writer.actor,
                ticket
                    .checks
                    .iter()
                    .filter(|check| dropped.contains(check))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
                body.from,
                body.to
            ),
        });
    }
    if !ops.is_empty() {
        let batch_request = BatchRequest {
            preconditions: Vec::new(),
            ops,
        };
        match batch::apply_automatic_in(
            &mut tx,
            &batch_request,
            &writer.actor,
            writer.machine.as_str(),
            now,
        ) {
            Ok(BatchOutcome::Applied(_)) => {}
            Ok(BatchOutcome::Conflict(_)) => {
                return Err(failure(409, "a ticket changed meanwhile; try again"));
            }
            Err(error) => return Err(store_failure(&error)),
        }
    }
    check_renames::drop_rows(&tx, &dropped).map_err(|e| store_failure(&e))?;
    tx.commit().map_err(|e| store_failure(&e.into()))?;
    Ok(Response::json(
        200,
        &json!(RenamedDropped {
            checks: dropped,
            tickets: held.into_iter().map(|ticket| ticket.id).collect(),
        }),
    ))
}

/// Give a check switched off by hand its owner: `named` when the request names a ticket, else
/// its family's triage ticket when no open ticket owns it yet. Returns the ticket that owns it.
/// A hand switch-off used to count as deliberate and get no owner, so on 2026-12-17, 87 checks
/// switched off with `ignite flaky off` stayed off with nobody to repair or retire them.
fn own(
    tx: &mut rusqlite::Transaction,
    switch: &check_state::Switch,
    named: Option<&str>,
) -> Result<Option<String>, Response> {
    let fail = |e: StoreError| store_failure(&e);
    let check = switch.check;
    let first_bad = orphaned_off::latest_verified_tip(tx)
        .map_err(fail)?
        .unwrap_or_default();
    let had_regression = orphaned_off::has_regression(tx, check).map_err(fail)?;
    let line = orphaned_off::describe(tx, check, false).map_err(fail)?;
    let Some(named) = named else {
        if !orphaned_off::is_unowned(tx, check).map_err(fail)? {
            return triage::holder(tx, check).map_err(fail);
        }
        let family: String = tx
            .query_row(
                "SELECT family FROM checks WHERE name = ?1",
                [check],
                |row| row.get(0),
            )
            .map_err(|e| store_failure(&e.into()))?;
        let why = format!(
            "{} switched this check in `{family}` off by hand and named no ticket to own it.",
            switch.actor
        );
        let member = triage::Member {
            name: check.to_owned(),
            had_regression,
            line,
        };
        triage::hold(tx, &family, &[member], &first_bad, &why, switch.at).map_err(fail)?;
        return triage::holder(tx, check).map_err(fail);
    };
    let ticket = tickets::resolve(tx, named)
        .map_err(fail)?
        .ok_or_else(|| failure(404, &format!("no ticket named {named}")))?;
    let ticket = ticket.as_str();
    if had_regression {
        tx.execute(
            "UPDATE regressions SET ticket = ?1, state = ?2, platform = coalesce(platform, '')
                     WHERE check_name = ?3",
            rusqlite::params![ticket, tips::REOPENED, check],
        )
    } else {
        tx.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, platform, state)
             VALUES (?1, ?2, ?3, ?3, '', ?4)",
            rusqlite::params![check, ticket, first_bad, tips::OPEN],
        )
    }
    .map_err(|e| store_failure(&e.into()))?;
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Comment {
            id: ticket.to_owned(),
            text: format!(
                "{} switched {check} off by hand and named this ticket to own it. It was {line} \
                 This ticket holds it until a landing switches it back on or retires it.",
                switch.actor
            ),
        }],
    };
    match batch::apply_in(tx, &request, switch.actor, switch.machine, switch.at) {
        Ok(BatchOutcome::Applied(_)) => Ok(Some(ticket.to_owned())),
        Ok(BatchOutcome::Conflict(_)) => Err(failure(
            409,
            &format!("the comment on {ticket} conflicted; try again"),
        )),
        Err(error) => Err(store_failure(&error)),
    }
}

/// Says on the check's flaky ticket who switched it, from where, and why.
fn comment(
    tx: &mut rusqlite::Transaction,
    ticket: &str,
    switch: &check_state::Switch,
    previous: CheckState,
) -> Result<(), Response> {
    let mut text = format!(
        "{} on machine {} switched {} {} by hand (it was {}).",
        switch.actor,
        switch.machine,
        switch.check,
        word(switch.state),
        word(previous)
    );
    if !switch.note.is_empty() {
        text.push_str("\n\n");
        text.push_str(switch.note);
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Comment {
            id: ticket.to_owned(),
            text,
        }],
    };
    match batch::apply_in(tx, &request, switch.actor, switch.machine, switch.at) {
        Ok(BatchOutcome::Applied(_)) => Ok(()),
        Ok(BatchOutcome::Conflict(_)) => Err(failure(
            409,
            &format!("the comment on {ticket} conflicted; try again"),
        )),
        Err(error) => Err(store_failure(&error)),
    }
}

#[cfg(test)]
#[path = "check_state_tests.rs"]
mod tests;
