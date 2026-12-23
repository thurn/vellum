//! Taking a release train's repair back from a machine that stopped working on it.
//!
//! A train waits for its repair, so the hub does not wait two hours for a silent machine, as
//! [`super::offline`] does for every other ticket. After `[train] repair_silent_minutes` without
//! a heartbeat it offers the repair to the rest of the fleet. On 2026-12-23 cygnus went silent at
//! 8:05 AM Pacific with the repair of train 32, and the hub gave the repair back only 31 minutes
//! later, although two other machines had room for it.
//!
//! The silent machine may only have lost its network, with its worker still going. The release
//! therefore records who held the ticket ([`ReleasedOffline`]), and when the machine reports
//! again [`super::returning`] gives the ticket back to that worker or tells it that the ticket
//! is lost. The hub accepts a repair only from the session that holds its ticket, so two sessions
//! never both land one.
//!
//! [`ReleasedOffline`]: ignite_core::protocol::returning::ReleasedOffline

use std::collections::BTreeMap;

use ignite_core::fleet::{FleetSettings, MachineState};
use ignite_core::ids::{MachineId, SessionId, TreeId};
use ignite_core::protocol::tickets::{Status, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::fleet_settings::{self, ONLINE_SECONDS};
use ignite_store::hub::{candidate_round, fleet, rows};
use rusqlite::{Connection, Transaction};

use super::{last_holder, offline, parse_time, train_repairs};
use crate::routes::dispatch::{SAVED_BRANCH, placeable::Placement};

/// The machines as one upkeep pass sees them.
pub(super) struct Fleet {
    pub machines: Vec<rows::Machine>,
    settings: FleetSettings,
    stuck: BTreeMap<String, Timestamp>,
    /// How long a repair's machine may be silent, in seconds.
    silent_s: f64,
}

impl Fleet {
    pub fn load(conn: &Connection) -> Result<Self> {
        let minutes = candidate_round::policy(conn)?
            .and_then(|policy| policy.train)
            .map_or(0, |train| train.repair_silent_minutes);
        Ok(Self {
            machines: fleet::machines(conn)?,
            settings: fleet_settings::settings(conn)?,
            stuck: fleet_settings::storage_stuck_map(conn)?,
            silent_s: if minutes == 0 {
                ONLINE_SECONDS
            } else {
                f64::from(minutes) * 60.0
            },
        })
    }

    pub fn available(&self, machine: &rows::Machine, now: Timestamp) -> bool {
        fleet_settings::machine_online_and_active(machine, &self.settings, &self.stuck, now)
    }

    /// Whether `machine` is switched off, or reported a stuck trees drive and nothing since.
    fn withdrawn(&self, machine: &rows::Machine) -> bool {
        self.settings.machine(&machine.name).state == MachineState::Off
            || fleet_settings::storage_stuck_active(&self.stuck, machine)
    }

    /// Whether the cloud, or a machine other than `holder` that is reporting now, could take
    /// `ticket`: its pins, operating system, check families and needs allow it.
    fn another_can_take(
        &self,
        conn: &Connection,
        ticket: &Ticket,
        holder: &rows::Machine,
        now: Timestamp,
    ) -> Result<bool> {
        let reporting = |machine: &rows::Machine| {
            machine.id != holder.id
                && !self.withdrawn(machine)
                && silence(machine, now).is_ok_and(|silent| silent < self.silent_s)
        };
        let cloud = self.settings.cloud();
        let cloud = cloud.enabled || cloud.codex_sessions > 0;
        let others = Placement::load_among(conn, reporting, cloud, now)?;
        Ok(!others.declares_nothing() && others.refusal(conn, &ticket.id, now)?.is_none())
    }
}

/// The seconds since `machine`'s last heartbeat.
fn silence(machine: &rows::Machine, now: Timestamp) -> Result<f64> {
    Ok(now.seconds_since(parse_time(&machine.last_seen)?))
}

/// Returns the repair `ticket` to the queue when the machine that holds it stopped reporting and
/// something else can take it, or when that machine is switched off, has a stuck drive or is
/// unknown. A repair that only its silent machine can take stays there until
/// [`offline::release_claims`] releases it with the machine's other tickets.
pub(super) fn requeue_abandoned(
    tx: &mut Transaction<'_>,
    ticket: &Ticket,
    fleet: &Fleet,
    now: Timestamp,
) -> Result<()> {
    if ticket.status != Status::InProgress {
        return Ok(());
    }
    let held_s = now.seconds_since(ticket.claimed_at.unwrap_or(ticket.updated_at));
    let holder = ticket
        .machine
        .as_ref()
        .and_then(|id| fleet.machines.iter().find(|m| m.id == id.as_str()));
    let abandoned = match holder {
        Some(machine) if !fleet.withdrawn(machine) => {
            silence(machine, now)? >= fleet.silent_s
                && held_s >= fleet.silent_s
                && fleet.another_can_take(tx, ticket, machine, now)?
        }
        _ => held_s >= ONLINE_SECONDS,
    };
    if !abandoned {
        return Ok(());
    }
    // A machine that is switched off but still reports would take the ticket straight back with
    // its next heartbeat, so its session gets no claim to return to.
    let returns = holder.filter(|machine| {
        fleet_settings::storage_stuck_active(&fleet.stuck, machine)
            || silence(machine, now).is_ok_and(|silent| silent >= fleet.silent_s)
    });
    let record = match returns {
        Some(machine) => {
            let provider = tx.query_row(
                "SELECT provider FROM tickets WHERE id = ?1",
                [ticket.id.as_str()],
                |row| row.get(0),
            )?;
            offline::released_record(
                &machine.id,
                ticket.session.as_ref().map(SessionId::as_str),
                ticket.tree.as_ref().map(TreeId::as_str),
                provider,
                now,
            )
        }
        None => None,
    };
    // An earlier release may have reserved the ticket for a session of the machine that is now
    // silent. Dispatch would hold the repair for that session for ten more minutes.
    if let Some(forget) = last_holder::update(ticket, None) {
        train_repairs::apply(tx, vec![forget], now)?;
    }
    offline::give_back(
        tx,
        offline::Claim {
            id: ticket.id.as_str(),
            assignee: ticket.assignee.as_deref(),
            machine: ticket.machine.as_ref().map(MachineId::as_str),
            record,
            text: comment(ticket, holder, fleet),
        },
        now,
    )?;
    Ok(())
}

/// The comment that says which machine lost the repair, when it last reported and where the work
/// is.
fn comment(ticket: &Ticket, holder: Option<&rows::Machine>, fleet: &Fleet) -> String {
    let why = match holder {
        Some(machine) => {
            let (name, id, seen) = (&machine.name, &machine.id, &machine.last_seen);
            if fleet.settings.machine(name).state == MachineState::Off {
                format!("machine {name} ({id}) is switched off and last reported at {seen}")
            } else if fleet.withdrawn(machine) {
                format!(
                    "the trees drive of machine {name} ({id}) is stuck, and it last reported at {seen}"
                )
            } else {
                format!("machine {name} ({id}) has not reported since {seen}")
            }
        }
        None => ticket.machine.as_ref().map_or_else(
            || "no machine is recorded for the claim".to_owned(),
            |id| format!("{id}, which held the claim, is not a registered machine"),
        ),
    };
    let saved = match ticket.metadata.get(SAVED_BRANCH).and_then(|b| b.as_str()) {
        Some(branch) => format!("Work saved earlier is on the remote at `{branch}`."),
        None => "The hub has no record of saved work.".to_owned(),
    };
    let tree = ticket
        .tree
        .as_ref()
        .map_or(String::new(), |tree| format!(" ({tree})"));
    let unsaved = if holder.is_some() {
        format!(" Any work not saved stays in that machine's tree{tree}.")
    } else {
        String::new()
    };
    format!(
        "Released by the hub: {why}, and a release train waits for this repair. {saved}{unsaved} \
         The ticket is back in the queue with its original deadline."
    )
}
