//! Holds that `ignite release --hold-until` puts on a released ticket, so the pool is not
//! offered it until a time passes, the landings freeze ends, or another ticket closes.
//!
//! Without a hold, a ticket goes back to `open` and the next idle worker may claim it at once.
//! In December 2026 the operator told a worker to stop because its ticket could not land while
//! the landings freeze held; the worker released it, another worker claimed it 51 seconds later
//! and ran about five more machine-hours of checks on a ticket that still could not land. The
//! same month, cloud sessions released tickets whose landings a check failing on staging
//! refused, with notes saying they were blocked until that failure's verification ticket
//! closed; each was claimed again within seconds and ran the same gate into the same failure.
//!
//! Every hold is the ticket's `defer_until`, which readiness already honours (rule 1 of
//! `ignite_core::ready`), so neither dispatch nor `ignite ticket ready` offers a held ticket:
//!
//! - A hold until a time sets `defer_until` to that time.
//! - A hold until the freeze ends sets `defer_until` to when the emergency in force lapses
//!   (`Emergency::expires_at`) and marks the ticket with [`HOLD_FREEZE`]. Upkeep renews the
//!   freeze on every pass, so [`sync`] moves each marked ticket's `defer_until` along with it,
//!   and once no emergency refuses the ticket's landing, it clears `defer_until` and the mark.
//!   If upkeep stops running, the hold still ends when the emergency it copied lapses.
//! - A hold until a ticket closes sets `defer_until` [`TICKET_HOLD_LASTS_S`] ahead and marks
//!   the ticket with [`HOLD_TICKET`], naming the other ticket. [`sync`] clears both once that
//!   ticket closes or is deleted. If it stays open past the limit, the hold lapses anyway, so a
//!   blocker that nobody works on does not hide the held ticket for ever: the next worker meets
//!   the blocker again and holds the ticket again. When the other ticket is a regression ticket
//!   and the hub knows which of its checks stopped the held landing, the hold also ends once
//!   those checks pass on `staging` (see [`passed`]).
//!
//! - A hold until a native sweep sets `defer_until` [`SWEEP_HOLD_LASTS_S`] ahead and marks the
//!   ticket with [`HOLD_SWEEP`], naming the landed fix. [`sync`] ends it early when the fix
//!   fails, is reverted, or a new check joins the ticket, and comments when it lapses (see
//!   `super::regressions::native_wait`). A sweep that passes closes the ticket instead.
//!
//! - A hold until a release train accepts the repair sets `defer_until` to the train's deadline
//!   (or [`TRAIN_HOLD_LASTS_S`] ahead when it has none) and marks the ticket with
//!   [`HOLD_TRAIN`], naming the generation and that time. [`sync`] ends it once the generation
//!   accepts repairs (see `ignite_store::hub::train::settled::awaiting`), or once the train moves
//!   to another generation or finishes, so the next worker lands or reassesses the saved branch.
//!   On release train 15 a repair saved at 12:26 PM with `--hold-until <deadline>` stayed
//!   deferred for 107 minutes after its generation settled at 12:42 PM, and two more saved
//!   repairs waited 33 minutes past the next settlement. A hold someone replaced, such as a
//!   later `--hold-until <time>`, keeps its own time: [`sync`] only drops the mark.
//!
//! A release with `--hold-until freeze` while no emergency refuses the ticket's landing, or
//! with `--hold-until <ticket>` naming a ticket already closed, holds nothing, and its comment
//! says so.

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde_json::Value;

use ignite_core::ids::TicketId;
use ignite_core::protocol::emergency::Emergency;
use ignite_core::protocol::hub::ReleaseHold;
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, Ticket, TicketFields};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::Pin;
use ignite_store::Result;
use ignite_store::hub::{batch, emergency, tickets, train};

use super::filing::UPKEEP;
use super::regressions::native_wait::{self, SweepWait, Verdict};
pub use super::regressions::native_wait::{HOLD_SWEEP, SWEEP_HOLD_LASTS_S};

pub mod passed;
use passed::{HOLD_CHECKS, StoppedBy};

/// The ticket metadata key that marks a `defer_until` as a hold until the freeze ends.
pub const HOLD_FREEZE: &str = "hold_freeze";

/// The ticket metadata key that marks a `defer_until` as a hold until the ticket it names
/// closes.
pub const HOLD_TICKET: &str = "hold_ticket";

/// The ticket metadata key that marks a `defer_until` as a hold until a release train accepts
/// the ticket's repair. Its value is a [`TrainMark`].
pub const HOLD_TRAIN: &str = "hold_train";

/// The longest a hold until a release train accepts a repair lasts when the train has no
/// deadline: a day, as for a hold until a ticket closes.
pub const TRAIN_HOLD_LASTS_S: f64 = 24.0 * 3600.0;

/// What a hold until a release train accepts the repair waits on: the generation the train was
/// at when the worker released, and the `defer_until` the hold set.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TrainMark {
    pub pin: Pin,
    pub until: Timestamp,
}

/// The longest a hold until a ticket closes lasts: a day. A staging failure's verification
/// ticket usually closes within an hour, and its repair within a few.
pub const TICKET_HOLD_LASTS_S: f64 = 24.0 * 3600.0;

/// What a hold waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Until {
    /// Only its `defer_until`.
    Time,
    /// The landings freeze to end.
    Freeze,
    /// This ticket to close, or each of these checks on it to pass on `staging`. With no checks
    /// only the close ends the hold.
    Ticket(TicketId, Vec<StoppedBy>),
    /// A native sweep of a `master` that contains this fix.
    Sweep(SweepWait),
    /// The release train's generation at this pin to accept the ticket's repair.
    Train(Pin),
}

/// The hold a release starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The ticket's new `defer_until`.
    pub until: Timestamp,
    /// What ends the hold before `until`.
    pub on: Until,
}

impl Held {
    /// What the release's comment says about the hold.
    pub fn describe(held: Option<&Self>, asked: Option<&ReleaseHold>) -> Option<String> {
        match (held, asked) {
            (
                Some(Held {
                    on: Until::Freeze, ..
                }),
                _,
            ) => Some("Held until the landings freeze ends.".to_owned()),
            (
                Some(Held {
                    on: Until::Ticket(blocker, checks),
                    until,
                }),
                _,
            ) if checks.is_empty() => Some(format!(
                "Held until {blocker} closes, or until {until} if it is still open then."
            )),
            (
                Some(Held {
                    on: Until::Ticket(blocker, checks),
                    until,
                }),
                _,
            ) => {
                let names: Vec<_> = checks.iter().map(|c| format!("`{}`", c.check)).collect();
                Some(format!(
                    "Held until {blocker} closes, or sooner once its checks that stopped this \
                     landing pass on staging: {}. The hold ends at {until} if neither has \
                     happened by then.",
                    names.join(", ")
                ))
            }
            (
                Some(Held {
                    on: Until::Sweep(wait),
                    until,
                }),
                _,
            ) => Some(format!(
                "Held until a native sweep of a `master` that contains {} passes this ticket's \
                 checks, or until {until}. The ticket is offered again sooner if the sweep still \
                 fails with the fix, a new check fails, or the fix is reverted.",
                wait.fix
            )),
            (
                Some(Held {
                    on: Until::Train(pin),
                    until,
                }),
                _,
            ) => Some(format!(
                "Held until generation {} of release train {} has every verdict and the hub \
                 accepts the repair, or until {until}, the train's deadline. The hold ends sooner \
                 if another failure joins the repair, the train changes generation or finishes, so the next worker can \
                 check whether the saved fix still applies.",
                pin.generation, pin.train.0
            )),
            (Some(Held { until, .. }), _) => Some(format!("Held until {until}.")),
            (None, Some(ReleaseHold::Freeze)) => Some(
                "Not held: no emergency refuses this ticket's landing, so the pool may take it."
                    .to_owned(),
            ),
            (None, Some(ReleaseHold::Ticket(blocker))) => Some(format!(
                "Not held: {blocker} is already closed, so the pool may take this ticket."
            )),
            (None, Some(ReleaseHold::Train)) => Some(
                "Not held: the release train already accepts this repair, so the pool may take \
                 it and land the saved work."
                    .to_owned(),
            ),
            (None, _) => None,
        }
    }
}

/// The emergency in force that refuses `ticket`'s landing, if any. Both scopes refuse
/// landings, except for the emergency's own ticket and the tickets it allows to land.
fn refusing(freeze: Option<&Emergency>, ticket: &Ticket) -> Option<Timestamp> {
    freeze
        .filter(|e| e.refuses_landing(None, Some(&ticket.id)))
        .map(Emergency::expires_at)
}

/// Whether the ticket a hold waits for has closed. A deleted ticket ends the hold too.
fn closed(conn: &Connection, blocker: &str) -> Result<bool> {
    Ok(tickets::load(conn, blocker)?.is_none_or(|t| t.status == Status::Closed))
}

/// The hold that `asked` puts on `ticket` at `now`, or why it is refused.
pub fn begin(
    conn: &Connection,
    ticket: &Ticket,
    asked: Option<&ReleaseHold>,
    now: Timestamp,
) -> std::result::Result<Option<Held>, String> {
    match asked {
        None => Ok(None),
        Some(ReleaseHold::Until(until)) if *until <= now => Err(format!(
            "--hold-until {until} has already passed; name a later time"
        )),
        Some(ReleaseHold::Until(until)) => Ok(Some(Held {
            until: *until,
            on: Until::Time,
        })),
        Some(ReleaseHold::Freeze) => {
            let freeze = emergency::in_force(conn, now).map_err(|e| e.to_string())?;
            Ok(refusing(freeze.as_ref(), ticket).map(|until| Held {
                until,
                on: Until::Freeze,
            }))
        }
        Some(ReleaseHold::Ticket(blocker)) if *blocker == ticket.id => Err(format!(
            "--hold-until {blocker} names the ticket being released; name the ticket it waits on"
        )),
        Some(ReleaseHold::Ticket(blocker)) => {
            match tickets::load(conn, blocker.as_str()).map_err(|e| e.to_string())? {
                None => Err(format!("--hold-until {blocker}: no such ticket")),
                Some(other) if other.status == Status::Closed => Ok(None),
                Some(_) => Ok(Some(Held {
                    until: now.plus_seconds(TICKET_HOLD_LASTS_S),
                    on: Until::Ticket(
                        blocker.clone(),
                        passed::stopped_by(conn, &ticket.id, blocker).map_err(|e| e.to_string())?,
                    ),
                })),
            }
        }
        Some(ReleaseHold::Sweep(fix)) => Ok(Some(Held {
            until: now.plus_seconds(SWEEP_HOLD_LASTS_S),
            on: Until::Sweep(native_wait::begin(conn, ticket, fix)?),
        })),
        Some(ReleaseHold::Train) => {
            let awaiting = train::settled::awaiting(conn, &ticket.id, now)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!(
                        "--hold-until train: {} repairs no release train that is verifying or \
                         repairing",
                        ticket.id
                    )
                })?;
            Ok((!awaiting.repairable).then(|| Held {
                until: awaiting
                    .deadline
                    .filter(|deadline| *deadline > now)
                    .unwrap_or_else(|| now.plus_seconds(TRAIN_HOLD_LASTS_S)),
                on: Until::Train(awaiting.pin),
            }))
        }
    }
}

/// Moves each freeze hold along with the emergency in force, and ends the holds of tickets
/// whose landing no emergency refuses any more and of tickets whose blocker closed. Returns how
/// many holds ended.
pub fn sync(conn: &mut Connection, now: Timestamp) -> Result<usize> {
    let ids: Vec<String> = conn
        .prepare(
            "SELECT id FROM tickets WHERE status = 'open' \
             AND (json_extract(metadata, '$.hold_freeze') IS NOT NULL \
             OR json_extract(metadata, '$.hold_ticket') IS NOT NULL \
             OR json_extract(metadata, '$.hold_sweep') IS NOT NULL \
             OR json_extract(metadata, '$.hold_train') IS NOT NULL) ORDER BY id",
        )?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    if ids.is_empty() {
        return Ok(0);
    }
    let freeze = emergency::in_force(conn, now)?;
    let mut ops = Vec::new();
    let mut ended = 0;
    for id in ids {
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        let holding = ticket.defer_until.is_some_and(|until| until >= now);
        if ticket.metadata.contains_key(HOLD_TRAIN) {
            ended += train_wait(conn, &ticket, now, &mut ops)?;
            continue;
        }
        if ticket.metadata.contains_key(HOLD_SWEEP) {
            ended += sweep(conn, &ticket, holding, now, &mut ops)?;
            continue;
        }
        if let Some(blocker) = ticket.metadata.get(HOLD_TICKET).and_then(Value::as_str) {
            let ended_now = holding && closed(conn, blocker)?;
            if holding && !ended_now {
                continue;
            }
            if ended_now {
                ended += 1;
                let note = tickets::load(conn, blocker)?
                    .map(|ticket| super::triage::owner_work_note(&ticket))
                    .unwrap_or_default();
                let mut text = format!(
                    "{blocker} closed, so the hold from \
                     `ignite release --hold-until {blocker}` ended."
                );
                if !note.is_empty() {
                    text.push(' ');
                    text.push_str(&note);
                }
                ops.push(Operation::Comment {
                    id: id.clone(),
                    text,
                });
            }
            ops.push(unhold(id, ended_now, HOLD_TICKET));
            continue;
        }
        let (defer_until, unmark) = match refusing(freeze.as_ref(), &ticket) {
            // Someone cleared or changed the deferral, or it lapsed: only the mark is left.
            _ if !holding => (None, true),
            Some(until) if ticket.defer_until == Some(until) => continue,
            Some(until) => (Some(Some(until)), false),
            None => {
                ended += 1;
                ops.push(Operation::Comment {
                    id: id.clone(),
                    text: "The landings freeze ended, so the hold from \
                           `ignite release --hold-until freeze` ended too."
                        .to_owned(),
                });
                (Some(None), true)
            }
        };
        ops.push(Operation::Update {
            id,
            set: Some(TicketFields {
                defer_until,
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::default(),
            unset_meta: if unmark {
                vec![HOLD_FREEZE.to_owned()]
            } else {
                Vec::new()
            },
        });
    }
    if ops.is_empty() {
        return Ok(0);
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    batch::apply(conn, &request, UPKEEP.actor, UPKEEP.machine, now)?;
    Ok(ended)
}

/// Ends, renews or keeps the wait of `ticket` for a native sweep, adding the operations to
/// `ops`. Returns 1 when the hold ended early.
fn sweep(
    conn: &Connection,
    ticket: &Ticket,
    holding: bool,
    now: Timestamp,
    ops: &mut Vec<Operation>,
) -> Result<usize> {
    let id = ticket.id.to_string();
    let Some(wait) = SweepWait::of(ticket) else {
        ops.push(unhold(id, false, HOLD_SWEEP));
        return Ok(0);
    };
    if !holding {
        // Someone cleared the deferral, or it lapsed. Say so only when it lapsed.
        if ticket.defer_until.is_some() {
            ops.push(Operation::Comment {
                id: id.clone(),
                text: format!(
                    "No native sweep proved {} repaired this ticket's checks in time, so the \
                     hold from `ignite release --hold-until sweep:{}` lapsed and the ticket is \
                     offered again.",
                    wait.fix, wait.fix
                ),
            });
        }
        ops.push(unhold(id, false, HOLD_SWEEP));
        return Ok(0);
    }
    match native_wait::check(conn, ticket, &wait, now)? {
        Verdict::Wait(None) => Ok(0),
        Verdict::Wait(Some(renewed)) => {
            ops.push(Operation::Update {
                id,
                set: None,
                add_labels: Vec::new(),
                remove_labels: Vec::new(),
                set_meta: [(HOLD_SWEEP.to_owned(), renewed.to_value())].into(),
                unset_meta: Vec::new(),
            });
            Ok(0)
        }
        Verdict::Wake(reason) => {
            ops.push(Operation::Comment {
                id: id.clone(),
                text: reason,
            });
            ops.push(unhold(id, true, HOLD_SWEEP));
            Ok(1)
        }
    }
}

/// A saved repair only covers the failures on the ticket when its worker released it.
pub(super) fn wake_for_failure(ticket: &Ticket, pin: &Pin, check: &str) -> Option<Vec<Operation>> {
    let mark: TrainMark = serde_json::from_value(ticket.metadata.get(HOLD_TRAIN)?.clone()).ok()?;
    if mark.pin != *pin || ticket.defer_until != Some(mark.until) {
        return None;
    }
    Some(vec![
        Operation::Comment {
            id: ticket.id.to_string(),
            text: format!(
                "The hold from `ignite release --hold-until train` ended because {check} joined this repair. Check the saved fix and repair the new failure before landing."
            ),
        },
        unhold(ticket.id.to_string(), true, HOLD_TRAIN),
    ])
}

/// Ends or keeps the hold of `ticket` until a release train accepts its repair, adding the
/// operations to `ops`. Returns 1 when the hold ended before its time.
fn train_wait(
    conn: &Connection,
    ticket: &Ticket,
    now: Timestamp,
    ops: &mut Vec<Operation>,
) -> Result<usize> {
    let id = ticket.id.to_string();
    let mark = ticket
        .metadata
        .get(HOLD_TRAIN)
        .and_then(|value| serde_json::from_value::<TrainMark>(value.clone()).ok());
    // Someone cleared or replaced the deferral, such as with a later `--hold-until <time>`:
    // that hold is theirs, so only the mark goes.
    let Some(mark) = mark.filter(|mark| ticket.defer_until == Some(mark.until)) else {
        ops.push(unhold(id, false, HOLD_TRAIN));
        return Ok(0);
    };
    if mark.until < now {
        ops.push(Operation::Comment {
            id: id.clone(),
            text: format!(
                "Release train {} reached {}, so the hold from `ignite release --hold-until \
                 train` ended.",
                mark.pin.train.0, mark.until
            ),
        });
        ops.push(unhold(id, false, HOLD_TRAIN));
        return Ok(0);
    }
    let reason = match train::settled::awaiting(conn, &ticket.id, now)? {
        None => format!(
            "Release train {} no longer has this repair: it finished, was rolled back, or the \
             repair moved. The hold from `ignite release --hold-until train` ended so that the \
             next worker can check whether the saved work is still needed.",
            mark.pin.train.0
        ),
        Some(awaiting) if awaiting.pin != mark.pin => format!(
            "Release train {} moved from generation {} to generation {} at {}, so the hold \
             from `ignite release --hold-until train` ended. Check that the saved fix still \
             applies to the new head before landing it: the hub accepts only a repair of the \
             current generation.",
            mark.pin.train.0, mark.pin.generation, awaiting.pin.generation, awaiting.pin.head
        ),
        Some(awaiting) if awaiting.repairable => format!(
            "Generation {} of release train {} now accepts the repair, so the hold from \
             `ignite release --hold-until train` ended. Land the saved work.",
            mark.pin.generation, mark.pin.train.0
        ),
        Some(_) => return Ok(0),
    };
    ops.push(Operation::Comment {
        id: id.clone(),
        text: reason,
    });
    ops.push(unhold(id, true, HOLD_TRAIN));
    Ok(1)
}

/// Removes the hold's `mark`, and its `defer_until` when `clear` says the hold ended rather
/// than lapsed or was changed by someone.
pub(super) fn unhold(id: String, clear: bool, mark: &str) -> Operation {
    let mut unset_meta = vec![mark.to_owned()];
    if mark == HOLD_TICKET {
        unset_meta.push(HOLD_CHECKS.to_owned());
    }
    Operation::Update {
        id,
        set: Some(TicketFields {
            defer_until: clear.then_some(None),
            ..TicketFields::default()
        }),
        add_labels: Vec::new(),
        remove_labels: Vec::new(),
        set_meta: BTreeMap::default(),
        unset_meta,
    }
}

/// The metadata a release writes for `held`: the mark of a hold that something other than its
/// time can end, and the removal of any other mark the ticket still carries.
pub fn metadata(ticket: &Ticket, held: Option<&Held>) -> (Vec<(String, Value)>, Vec<String>) {
    let mark = held.and_then(|Held { until, on }| match on {
        Until::Freeze => Some((HOLD_FREEZE, Value::Bool(true))),
        Until::Ticket(blocker, _) => {
            Some((HOLD_TICKET, Value::String(blocker.as_str().to_owned())))
        }
        Until::Sweep(wait) => Some((HOLD_SWEEP, wait.to_value())),
        Until::Train(pin) => serde_json::to_value(TrainMark {
            pin: pin.clone(),
            until: *until,
        })
        .ok()
        .map(|mark| (HOLD_TRAIN, mark)),
        Until::Time => None,
    });
    let mut mark: Vec<_> = mark
        .map(|(key, value)| (key.to_owned(), value))
        .into_iter()
        .collect();
    if let Some(Until::Ticket(blocker, checks)) = held.map(|held| &held.on)
        && !checks.is_empty()
    {
        mark.push((HOLD_CHECKS.to_owned(), passed::to_value(blocker, checks)));
    }
    let unmark = [
        HOLD_FREEZE,
        HOLD_TICKET,
        HOLD_CHECKS,
        HOLD_SWEEP,
        HOLD_TRAIN,
    ]
    .into_iter()
    .filter(|key| !mark.iter().any(|(kept, _)| kept == key))
    .filter(|key| ticket.metadata.contains_key(*key))
    .map(str::to_owned)
    .collect();
    (mark, unmark)
}
