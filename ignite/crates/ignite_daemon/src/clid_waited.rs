//! How long a finished command waits for its worker to hear of it.
//!
//! Time before the worker ends its turn or while another command still blocks the next turn
//! belongs to that work. Once the result is ready, archived provider holds account for the
//! time when a turn could not start. The rest is time in the worker loop.

use ignite_core::cli::{Slot, SlotState};
use ignite_core::ids::{SessionId, TreeId};
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::Record;
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;
use ignite_store::local::rows::CliSlot;
use ignite_store::local::{cli_hold_history, cli_slots as store, handles};
use rusqlite::Connection;

use super::{CliDaemon, messages, slot_of};
use crate::steps::uncovered::SHORTEST_S;
use crate::steps::waited::continuation_seconds;

/// The cause of the wait in its record's family.
const CAUSE: &str = "worker-resume";
const WORKER_LOOP: &str = "the CLI worker loop";

impl CliDaemon {
    /// Starts the next turn as soon as its results are available. A completed handle may
    /// still be in the activity list while the daemon publishes its final timings.
    pub(super) fn follow_waiting(
        &self,
        row: &CliSlot,
        slot: &Slot,
        session: &SessionId,
    ) -> Result<()> {
        if self.host.ending_ticket(session) {
            return Ok(());
        }
        let mut verbs = self.verbs_of(session);
        verbs.retain(|verb| {
            verb.handle
                .as_ref()
                .is_none_or(|h| !self.host.verb_finished(h))
        });
        if !verbs.is_empty()
            && (!messages::can_wake(&verbs)
                || !self.database(|conn| {
                    Ok(store::undelivered(conn, session.as_str())?
                        .iter()
                        .any(|message| message.urgent != 0))
                })?)
        {
            return Ok(());
        }
        if slot
            .ticket
            .as_ref()
            .is_some_and(|ticket| !self.host.holds_claim(session, ticket))
        {
            return self.retire_slot(row, session);
        }
        let runs: Vec<_> = verbs
            .into_iter()
            .filter_map(|verb| verb.handle)
            .filter(|handle| !self.host.verb_finished(handle))
            .map(|handle| handle.to_string())
            .collect();
        self.start_next(row, &runs)
    }

    /// Names the Ignite commit that this daemon's records carry.
    #[must_use]
    pub fn with_version(mut self, version: &str) -> CliDaemon {
        version.clone_into(&mut self.version);
        self
    }

    /// Records the wait for a ready continuation. An urgent message can start a turn while
    /// commands still run, so that turn does not have an interval of waiting for their results.
    pub(super) fn record_resume(&self, row: &CliSlot, now: Timestamp, runs: &[String]) {
        let slot = slot_of(row);
        let Some(session) = slot.session else {
            return;
        };
        let (SlotState::WaitingVerb, Some(handle), Some(machine)) =
            (slot.state, &row.wait_handle, &self.machine)
        else {
            return;
        };
        if !runs.is_empty() {
            return;
        }
        let ready = self.database(|conn| {
            let Some(command) = handles::get(conn, handle)?
                .filter(|command| command.session.as_deref() == Some(session.as_str()))
            else {
                return Ok(None);
            };
            let Some(finished) = command.finished_at.as_deref() else {
                return Ok(None);
            };
            let latest =
                handles::last_finished(conn, session.as_str(), finished, &now.to_string())?;
            Ok(latest
                .and_then(|at| Timestamp::parse(&at).ok())
                .map(|at| (command, at)))
        });
        let Some((command, finished)) = ready.unwrap_or_else(|error| {
            eprintln!("ignite: cannot read completion times for {session}: {error}");
            None
        }) else {
            return;
        };
        let last_finished = self
            .host
            .command(&session)
            .filter(|command| !command.running)
            .map_or(finished, |command| command.since.max(finished));
        if continuation_seconds(last_finished, slot.since, now) < SHORTEST_S {
            return;
        }
        let ready = slot
            .since
            .map_or(last_finished, |ended| ended.max(last_finished));
        let class = if command.verb == "land" {
            Class::Land
        } else {
            Class::Agent
        };
        let record = Record {
            ticket: slot.ticket,
            session: Some(session.clone()),
            tree: command.tree.and_then(|tree| TreeId::new(tree).ok()),
            family: Some(format!("{}:{CAUSE}", command.verb)),
            ..Record::timing(machine.clone(), class, now, self.version.clone())
        };
        let queued = self
            .pool
            .with_database(|conn| queue_resume_waits(conn, &row.app, ready, record));
        if let Err(error) = queued {
            eprintln!("ignite: the wait of {session} for its next turn not recorded: {error}");
        }
    }
}

/// Queues one record per hold or interval when the worker could resume.
fn queue_resume_waits(
    conn: &mut Connection,
    app: &str,
    ready: Timestamp,
    mut record: Record,
) -> Result<()> {
    let now = record.at;
    let tx = conn
        .transaction()
        .map_err(|error| super::store_error(&error.into()))?;
    let holds = cli_hold_history::overlapping(&tx, app, ready, now)
        .map_err(|error| super::store_error(&error))?;
    let mut queue = |from: Timestamp, to: Timestamp, why: &str| {
        let wall_s = to.seconds_since(from);
        if wall_s < SHORTEST_S {
            return Ok(());
        }
        record.at = to;
        record.wall_s = wall_s;
        record.waiting_for = Some(format!("{wall_s:.0} s: {why}"));
        crate::outbox::push_record(&tx, &record, now)
    };

    let mut from = ready;
    for hold in holds {
        let (Ok(since), Ok(ended)) = (
            Timestamp::parse(&hold.since),
            Timestamp::parse(&hold.ended_at),
        ) else {
            continue;
        };
        let since = since.max(from);
        let ended = ended.min(now);
        if ended <= since {
            continue;
        }
        queue(from, since, WORKER_LOOP)?;
        let why = format!("the {} CLI hold ({}): {}", app, hold.reason, hold.message);
        queue(since, ended, &why)?;
        from = ended;
    }
    queue(from, now, WORKER_LOOP)?;
    tx.commit()
        .map_err(|error| super::store_error(&error.into()))
}
