//! The dependency a ticket gets by default on the unlanded work of the session that filed it.
//!
//! A session that files a follow-up to its own unlanded change usually forgets to make the
//! follow-up depend on that change, and the pool hands the follow-up out within minutes, to a
//! session that cannot find the code it builds on. The hub therefore adds the dependency itself,
//! unless the filer opts out (`ignite ticket create --independent`).
//!
//! A held ticket that lands no code points the other way. An audit (label `audit`) or a ticket
//! that verifies an epic's acceptance files the fixes for what it found, and can close only once
//! they land, so a follow-up waiting on it would deadlock with it. For such a ticket the hub makes
//! the held ticket wait on the new one instead.

use rusqlite::Connection;

use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{BatchRequest, Dependency, EdgeKind, Operation, TicketType};

use crate::Result;
use crate::hub::batch::ancestors::VERIFIES_ACCEPTANCE;
use crate::hub::tickets::{collect_strings, resolve};

/// The label of a ticket that audits other work. It lands nothing, and waits for the fixes it
/// files.
pub const AUDIT_LABEL: &str = "audit";

/// Which ticket of an [`AddedDependency`] waits for the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Waiter {
    /// The new ticket waits for the held one to land: the default.
    New,
    /// The held ticket waits for the new one: the held ticket is an audit or verifies an epic's
    /// acceptance, lands nothing, and must wait for the fixes it files.
    Held,
}

/// A dependency [`add_filer_dependencies`] added.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct AddedDependency {
    /// The index of the create operation in the batch.
    pub op: usize,
    /// The ticket the filer holds, unlanded, on the other end of the edge.
    pub on: TicketId,
    /// Which of the two waits for the other.
    pub waiter: Waiter,
}

/// Adds a `blocks` dependency to each create in `batch` on every ticket that `actor` holds
/// (assignee, `in_progress`, not landed) that has the new ticket's parent. A create that
/// already lists the ticket, and an epic, gets none. A new ticket under a parent named
/// `$<index>` (created in the same batch) gets none, nor does a create that the batch already
/// makes the held ticket wait on with a `dep_add` of `$<index>`, as a coordinator's batch does:
/// the filer chose the direction, and the other edge would close a cycle. A root ticket matches a held root ticket,
/// since both have no parent. A child of the held ticket gets none either: a ticket waits for
/// its children, so the child cannot also wait for it (the hub rejects that as a cycle).
///
/// A held ticket that lands no code (labelled [`AUDIT_LABEL`], or verifying an epic's
/// acceptance) gets the reverse edge instead: a `dep_add` appended to `batch` makes it wait on
/// the new ticket, unless the create already lists it. The caller leaves those operations'
/// results out of its reply. Returns what it added.
pub fn add_filer_dependencies(
    conn: &Connection,
    batch: &mut BatchRequest,
    actor: &str,
) -> Result<Vec<AddedDependency>> {
    let held = collect_strings(
        conn,
        "SELECT id FROM tickets \
         WHERE assignee = ?1 AND status = 'in_progress' AND landed_at IS NULL ORDER BY id",
        &[actor],
    )?;
    let mut added = Vec::new();
    if held.is_empty() {
        return Ok(added);
    }
    let mut held_parents = Vec::new();
    let mut lands_nothing = Vec::new();
    for id in &held {
        let parent = collect_strings(
            conn,
            "SELECT parent FROM tickets WHERE id = ?1 AND parent IS NOT NULL",
            &[id],
        )?
        .pop();
        held_parents.push(parent);
        let marked = collect_strings(
            conn,
            "SELECT id FROM tickets WHERE id = ?1 AND (\
               EXISTS (SELECT 1 FROM json_each(tickets.labels) WHERE value = ?2) \
               OR json_extract(metadata, '$.' || ?3) IS NOT NULL)",
            &[id, AUDIT_LABEL, VERIFIES_ACCEPTANCE],
        )?;
        lands_nothing.push(!marked.is_empty());
    }
    let waits = batch_waits(conn, batch)?;
    let mut reverse = Vec::new();
    for (index, operation) in batch.ops.iter_mut().enumerate() {
        let Operation::Create {
            fields,
            parent,
            deps,
            ..
        } = operation
        else {
            continue;
        };
        if fields.ticket_type == Some(TicketType::Epic) {
            continue;
        }
        let name = parent
            .clone()
            .or_else(|| fields.parent.clone().flatten().map(String::from));
        let new_parent = match name.as_deref() {
            None => None,
            Some(name) if name.starts_with('$') => continue,
            Some(name) => match resolve(conn, name)? {
                Some(id) => Some(id.to_string()),
                None => continue,
            },
        };
        let mut listed = Vec::new();
        for dependency in deps.iter() {
            if let Some(id) = resolve(conn, &dependency.on)? {
                listed.push(id.to_string());
            }
        }
        for ((id, held_parent), &lands_nothing) in
            held.iter().zip(&held_parents).zip(&lands_nothing)
        {
            let waits_already = waits.contains(&(id.clone(), format!("${index}")));
            if *held_parent != new_parent || listed.contains(id) || waits_already {
                continue;
            }
            let waiter = if lands_nothing {
                reverse.push(Operation::DepAdd {
                    id: id.clone(),
                    on: format!("${index}"),
                    kind: Some(EdgeKind::Blocks),
                    external: false,
                });
                Waiter::Held
            } else {
                deps.push(Dependency {
                    on: id.clone(),
                    kind: Some(EdgeKind::Blocks),
                });
                Waiter::New
            };
            added.push(AddedDependency {
                op: index,
                on: id
                    .parse()
                    .map_err(|e| crate::StoreError::Invalid(format!("ticket ID: {e}")))?,
                waiter,
            });
        }
    }
    batch.ops.extend(reverse);
    Ok(added)
}

/// The waits that `batch`'s own `dep_add` operations add on tickets it creates: each waiting
/// ticket's resolved ID beside the `$<index>` it waits on.
fn batch_waits(conn: &Connection, batch: &BatchRequest) -> Result<Vec<(String, String)>> {
    let mut waits = Vec::new();
    for operation in &batch.ops {
        if let Operation::DepAdd { id, on, .. } = operation
            && on.starts_with('$')
            && let Some(waiter) = resolve(conn, id)?
        {
            waits.push((waiter.to_string(), on.clone()));
        }
    }
    Ok(waits)
}
