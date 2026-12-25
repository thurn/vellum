//! The two halves of `POST /next`. [`super::next`] chooses in a read snapshot and returns a
//! [`Choice`]; [`commit`] writes it inside an `IMMEDIATE` transaction, after checking with point
//! queries that what was chosen is still free.
//!
//! Choosing reads most of the queue (tickets, allocations, pins, families, machine speeds and
//! the backlog) and took 2 to 4 seconds on a busy hub. While it ran inside the `IMMEDIATE`
//! transaction, it held SQLite's write lock that long, and heartbeats, transcript appends and
//! result stores queued behind it. A snapshot takes no write lock, so only the writes below
//! hold it now. Another machine can reserve the chosen ticket in between; [`commit`] then
//! answers [`Committed::Taken`] and the caller chooses again.

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use ignite_core::dispatch::TicketKind;
use ignite_core::dispatch_pressure::HandoffWait;
use ignite_core::ids::{MachineId, SessionId, TicketId};
use ignite_core::protocol::hub::Reservation;
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::time::Timestamp;
use ignite_store::hub::{batch, fleet, placement_deferrals, tickets};
use ignite_store::{Result, StoreError};

use crate::upkeep::justiciar;

/// What the read half of `/next` chose, with the writes it needs.
pub struct Choice {
    pub pick: Pick,
    /// Tickets that waited for a better machine for the first time.
    pub deferrals: Vec<TicketId>,
}

impl Choice {
    pub(super) fn wait(wait: impl Into<HandoffWait>) -> Self {
        Choice {
            pick: Pick::Wait(wait.into()),
            deferrals: Vec::new(),
        }
    }
}

pub enum Pick {
    /// No ticket, and why.
    Wait(HandoffWait),
    /// An idle worker's live reservation, given again because its reply was lost, after
    /// releasing `blocked`.
    Again {
        reservation: Reservation,
        blocked: Vec<Reservation>,
    },
    /// Reservations that may no longer start. They are released and the queue is read again,
    /// because their workers are then idle and their tickets may be offered elsewhere.
    Release(Vec<Reservation>),
    /// A new reservation for `machine`.
    New {
        machine: MachineId,
        candidate: Candidate,
        cap: Option<Cap>,
        /// Tickets held (`in_progress` or reserved) on `machine` when a build ticket was chosen.
        /// Commit re-checks that no additional ticket was assigned to `machine` in between, so
        /// concurrent hand-offs or claims cannot push `machine` past its build-ticket limit.
        build_guard: Option<Vec<String>>,
        reserved_slot_note: Option<String>,
    },
}

/// The ticket, worker and provider chosen for a new reservation.
pub struct Candidate {
    pub ticket: TicketId,
    pub kind: TicketKind,
    pub session: Option<SessionId>,
    pub provider: Option<String>,
    pub master_blocker: bool,
    /// The machine's build-ticket limit when the ticket was chosen, recorded with the hand-off
    /// so that shedding counts from it after the limit falls (see
    /// `ignite_core::protocol::hub::shed`).
    pub build_limit: Option<u32>,
}

/// The `max_workers` cap of the chosen ticket's epic, which the choice relied on: the epic was
/// under it. `members` are the tickets in the epic's group.
pub struct Cap {
    pub max_workers: u32,
    pub members: Vec<String>,
}

/// What [`commit`] did.
pub enum Committed {
    /// The answer for the asking machine.
    Answer(std::result::Result<Reservation, HandoffWait>),
    /// The chosen ticket or worker was taken, or the epic filled, since the choice was read.
    Taken,
    /// Blocked reservations were released; the queue must be read again.
    Released,
}

/// Writes `choice` inside the caller's `IMMEDIATE` transaction, after checking that its ticket
/// and worker are still free. The caller has lapsed expired reservations in this transaction.
pub fn commit(conn: &mut Transaction, choice: Choice, now: Timestamp) -> Result<Committed> {
    for ticket in &choice.deferrals {
        placement_deferrals::record(conn, ticket, now)?;
    }
    Ok(match choice.pick {
        Pick::Wait(wait) => Committed::Answer(Err(wait)),
        Pick::Release(blocked) => {
            release(conn, &blocked)?;
            Committed::Released
        }
        Pick::Again {
            reservation,
            blocked,
        } => {
            release(conn, &blocked)?;
            let corrected = conn.execute(
                "UPDATE reservations SET master_blocker = ?3 WHERE ticket = ?1 AND code = ?2",
                params![
                    reservation.ticket.as_str(),
                    reservation.code,
                    reservation.master_blocker
                ],
            )?;
            if corrected == 0 {
                Committed::Taken
            } else {
                Committed::Answer(Ok(reservation))
            }
        }
        Pick::New {
            machine,
            candidate,
            cap,
            build_guard,
            reserved_slot_note,
        } => {
            if free(
                conn,
                &machine,
                &candidate,
                cap.as_ref(),
                build_guard.as_deref(),
                now,
            )? {
                let ticket = candidate.ticket.clone();
                let reservation = reserve(conn, &machine, candidate, now)?;
                if let Some(note) = reserved_slot_note {
                    record_reserved_slot_note(conn, &ticket, &note, now)?;
                }
                Committed::Answer(Ok(reservation))
            } else {
                Committed::Taken
            }
        }
    })
}

/// Records on a stall ticket that it used a reserved build slot, through a batch so the comment
/// reaches the ticket feed. A reservation that lapses and is made again on the same machine
/// writes the same note, which is skipped so the ticket does not repeat it.
fn record_reserved_slot_note(
    conn: &mut Transaction,
    ticket: &TicketId,
    note: &str,
    now: Timestamp,
) -> Result<()> {
    let last: Option<String> = conn
        .query_row(
            "SELECT text FROM comments WHERE ticket = ?1 ORDER BY n DESC LIMIT 1",
            [ticket.as_str()],
            |row| row.get(0),
        )
        .optional()?;
    if last.as_deref() == Some(note) {
        return Ok(());
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Comment {
            id: ticket.to_string(),
            text: note.to_owned(),
        }],
    };
    batch::apply_automatic_in(conn, &request, "ignite-dispatch", "", now)?;
    Ok(())
}

/// Whether the live reservation of `ticket` still has `code` and has not been launched, as a
/// manual cloud reservation the launcher has not launched.
pub fn waiting_manual(conn: &Connection, ticket: &TicketId, code: &str) -> Result<bool> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM reservations
             WHERE ticket = ?1 AND code = ?2 AND manual = 1 AND launched_at IS NULL",
            params![ticket.as_str(), code],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// Releases each reservation that still has the code it had when it was read, so a reservation
/// made for the ticket since then is left alone.
fn release(conn: &Connection, blocked: &[Reservation]) -> Result<()> {
    for reservation in blocked {
        conn.execute(
            "DELETE FROM reservations WHERE ticket = ?1 AND code = ?2",
            params![reservation.ticket.as_str(), reservation.code],
        )?;
    }
    Ok(())
}

/// Whether the candidate can still be reserved: its ticket is open, unassigned and unreserved,
/// its worker holds no reservation, its epic is still under its cap, and (for a build ticket)
/// no new ticket was assigned to `machine` while the choice was read.
fn free(
    conn: &Connection,
    machine: &MachineId,
    candidate: &Candidate,
    cap: Option<&Cap>,
    build_guard: Option<&[String]>,
    now: Timestamp,
) -> Result<bool> {
    let id = candidate.ticket.as_str();
    let ticket_free: Option<(bool, bool)> = conn
        .query_row(
            "SELECT t.status = 'open' AND t.assignee IS NULL
                AND NOT EXISTS (SELECT 1 FROM dispatch_slices s WHERE s.member=t.id AND s.leader!=s.member)
                AND NOT EXISTS (SELECT 1 FROM reservations r WHERE r.ticket = t.id),
                (coalesce(json_type(t.metadata, '$.' || ?2) = 'object', 0)
                 OR json_type(t.metadata, '$.candidate_incident') IS NOT NULL
                 OR coalesce(json_extract(t.metadata, '$.ignite_fault.category') = ?3, 0))
             FROM tickets t WHERE t.id = ?1",
            [id, justiciar::DIAGNOSIS_KEY, justiciar::TRAIN_STALL],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((true, diagnosed)) = ticket_free else {
        return Ok(false);
    };
    if diagnosed
        && let Some(ticket) = tickets::load(conn, id)?
        && (justiciar::parked_master_lag(conn, &ticket, now)?
            || crate::upkeep::incidents::parked(conn, &ticket, now)?)
    {
        return Ok(false);
    }
    if let Some(session) = &candidate.session {
        let busy: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM reservations WHERE session = ?1)",
            [session.as_str()],
            |row| row.get(0),
        )?;
        if busy {
            return Ok(false);
        }
    }
    if let Some(cap) = cap {
        let members = serde_json::to_string(&cap.members)
            .map_err(|error| StoreError::Invalid(error.to_string()))?;
        let held: u32 = conn.query_row(
            "SELECT count(*) FROM json_each(?1) m
             WHERE EXISTS (SELECT 1 FROM tickets t
                           WHERE t.id = m.value AND t.status = 'in_progress')
                OR EXISTS (SELECT 1 FROM reservations r WHERE r.ticket = m.value)",
            [members],
            |row| row.get(0),
        )?;
        if held >= cap.max_workers {
            return Ok(false);
        }
    }
    if let Some(held_before) = build_guard {
        let seen = serde_json::to_string(held_before)
            .map_err(|error| StoreError::Invalid(error.to_string()))?;
        let added: bool = conn.query_row(
            "SELECT EXISTS (
                 SELECT 1 FROM tickets
                 WHERE status = 'in_progress' AND machine = ?1
                   AND id NOT IN (SELECT value FROM json_each(?3))
                 UNION ALL
                 SELECT 1 FROM reservations
                 WHERE machine = ?1 AND expires_at > ?2
                   AND ticket NOT IN (SELECT value FROM json_each(?3))
             )",
            params![machine.as_str(), now.to_string(), seen],
            |row| row.get(0),
        )?;
        if added {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn reserve(
    conn: &Connection,
    machine: &MachineId,
    candidate: Candidate,
    now: Timestamp,
) -> Result<Reservation> {
    let code = fleet::reservation_code()?;
    let build_limit = candidate.build_limit;
    let session = match candidate.session {
        Some(session) => session,
        None => format!("reservation-{}", fleet::reservation_code()?)
            .parse()
            .map_err(|error: ignite_core::ids::IdError| StoreError::Invalid(error.to_string()))?,
    };
    let reservation = Reservation {
        provider: candidate.provider,
        master_blocker: candidate.master_blocker,
        ticket: candidate.ticket,
        machine: machine.clone(),
        session,
        expires_at: fleet::reservation_expiry(now),
        code,
    };
    fleet::reserve(conn, &reservation)?;
    let kind = match candidate.kind {
        TicketKind::Regression => "regression",
        TicketKind::Improvement => "improvement",
        TicketKind::Ordinary => "product",
    };
    fleet::record_handoff(
        conn,
        machine.as_str(),
        reservation.ticket.as_str(),
        kind,
        build_limit,
        now,
    )?;
    Ok(reservation)
}
