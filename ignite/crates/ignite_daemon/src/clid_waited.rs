//! How long a finished command waits for its worker to hear of it.
//!
//! A worker ends its turn while its landing runs, and the loop starts the worker's next turn once
//! the landing has finished. No turn starts while the provider is on a CLI hold, so the result
//! of a landing that finishes during one waits for the hold to end. Nothing recorded that: on
//! December 27, 2026 three landings of two hours had gaps of 8 to 13 minutes between their
//! records, which read as stalls of the landing's own steps. Each such wait is now a record like
//! those of [`crate::steps::waited`]: verb `wait`, family `<verb>:worker-resume`. The interval
//! starts when the worker has ended its turn and the last blocking command has finished.

use ignite_core::cli::{Hold, Slot, SlotState};
use ignite_core::ids::{SessionId, TreeId};
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::Record;
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;
use ignite_store::local::rows::CliSlot;
use ignite_store::local::{cli_slots as store, handles};

use super::{CliDaemon, lock, messages, slot_of};
use crate::steps::uncovered::SHORTEST_S;
use crate::steps::waited::continuation_seconds;

/// The cause of the wait in its record's family.
const CAUSE: &str = "worker-resume";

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

    /// Notes that `hold` keeps the worker in `row` from its next turn.
    pub(super) fn kept_waiting(&self, row: &CliSlot, hold: &Hold) {
        let slot = slot_of(row);
        if let (SlotState::WaitingVerb, Some(session)) = (slot.state, slot.session) {
            let why = format!(
                "the {} CLI hold ({}): {}",
                hold.app,
                hold.reason.as_str(),
                hold.message
            );
            lock(&self.kept_by).insert(session, why);
        }
    }

    /// Records the wait for a ready continuation. An urgent message can start a turn while
    /// commands still run, so that turn does not have an interval of waiting for their results.
    pub(super) fn record_resume(&self, row: &CliSlot, now: Timestamp, runs: &[String]) {
        let slot = slot_of(row);
        let Some(session) = slot.session else {
            return;
        };
        let kept_by = lock(&self.kept_by).remove(&session);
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
        let wall_s = continuation_seconds(last_finished, slot.since, now);
        if wall_s < SHORTEST_S {
            return;
        }
        let class = if command.verb == "land" {
            Class::Land
        } else {
            Class::Agent
        };
        let why = kept_by.as_deref().unwrap_or("the worker's next turn");
        let record = Record {
            ticket: slot.ticket,
            session: Some(session.clone()),
            tree: command.tree.and_then(|tree| TreeId::new(tree).ok()),
            family: Some(format!("{}:{CAUSE}", command.verb)),
            wall_s,
            waiting_for: Some(format!("{wall_s:.0} s: {why}")),
            ..Record::timing(machine.clone(), class, now, self.version.clone())
        };
        let queued = self
            .pool
            .with_database(|conn| crate::outbox::push_record(conn, &record, now));
        if let Err(error) = queued {
            eprintln!("ignite: the wait of {session} for its next turn not recorded: {error}");
        }
    }
}
