//! How long a finished command waits for its worker to hear of it.
//!
//! A worker ends its turn while its landing runs, and the loop starts the worker's next turn once
//! the landing has finished. No turn starts while the provider is on a CLI hold, so the result
//! of a landing that finishes during one waits for the hold to end. Nothing recorded that: on
//! December 27, 2026 three landings of two hours had gaps of 8 to 13 minutes between their
//! records, which read as stalls of the landing's own steps. Each such wait is now a record like
//! those of [`crate::steps::waited`]: verb `wait`, family `<verb>:worker-resume`, dated from the
//! end of the command to the start of the turn, with the hold in `waiting_for`.

use ignite_core::cli::{Hold, SlotState};
use ignite_core::ids::TreeId;
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::Record;
use ignite_core::time::Timestamp;
use ignite_store::local::handles;
use ignite_store::local::rows::CliSlot;

use super::{CliDaemon, lock, slot_of};

/// The cause of the wait in its record's family.
const CAUSE: &str = "worker-resume";

/// The shortest wait that is recorded, in seconds. The loop looks at each slot about once a
/// second, so an ordinary resume takes one or two.
const SHORTEST_S: f64 = 5.0;

impl CliDaemon {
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

    /// Records how long the command that the worker in `row` waited on had been finished when
    /// its next turn started, just now. `row` is the slot as it was before that turn.
    pub(super) fn record_resume(&self, row: &CliSlot) {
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
        let command = self.database(|conn| handles::get(conn, handle));
        let Some(command) = command.unwrap_or_else(|error| {
            eprintln!("ignite: cannot read {handle}, which {session} waited for: {error}");
            None
        }) else {
            return;
        };
        let finished = command.finished_at.as_deref();
        let Some(finished) = finished.and_then(|at| Timestamp::parse(at).ok()) else {
            return;
        };
        let now = self.now();
        // A command that finished before the turn ended kept nobody waiting until then.
        let from = slot.since.map_or(finished, |ended| ended.max(finished));
        let wall_s = now.seconds_since(from);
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
