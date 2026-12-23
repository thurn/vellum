//! The mark in the machine's local database that a landing holds the integration branch's lease
//! for its turn (see `super::by_verdict`), so that the scheduler serves its commands ahead of
//! other landings and of agents ([`crate::sched::Urgency::Turn`]): every other landing waits
//! for them.
//!
//! The landing and the code that asks for cores read the same database, as for a rush (see
//! [`crate::rush`]). The mark names the time the turn must end by, so one left behind by a
//! landing that died stops counting then.

use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use ignite_core::ids::TicketId;
use ignite_core::time::Timestamp;
use ignite_store::local::pool as settings;

use crate::handles::lock;

/// The local setting that holds the mark, as JSON.
const KEY: &str = "landing-turn";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Mark {
    ticket: TicketId,
    until: Timestamp,
}

fn load(conn: &Connection) -> Option<Mark> {
    let text = settings::setting(conn, KEY).ok()??;
    serde_json::from_str(&text).ok()
}

/// Whether a landing of `ticket` on this machine has its turn at `now`.
pub(crate) fn has_turn(conn: &Connection, now: Timestamp, ticket: &TicketId) -> bool {
    load(conn).is_some_and(|mark| mark.ticket == *ticket && now < mark.until)
}

/// Keeps the mark until it is dropped.
pub(super) struct Marked {
    db: Arc<Mutex<Connection>>,
    mark: Mark,
}

/// Marks that the landing of `ticket` has its turn until `until` at the latest.
pub(super) fn mark(db: &Arc<Mutex<Connection>>, ticket: &TicketId, until: Timestamp) -> Marked {
    let mark = Mark {
        ticket: ticket.clone(),
        until,
    };
    let text = serde_json::to_string(&mark).ok();
    if let Err(error) = settings::set_setting(&lock(db), KEY, text.as_deref()) {
        eprintln!("ignite: the turn of {ticket} was not marked: {error}");
    }
    Marked {
        db: db.clone(),
        mark,
    }
}

impl Drop for Marked {
    fn drop(&mut self) {
        let conn = lock(&self.db);
        // Another landing's turn may have begun since this one's lease was lost.
        if load(&conn).as_ref() == Some(&self.mark) {
            let _ = settings::set_setting(&conn, KEY, None);
        }
    }
}
