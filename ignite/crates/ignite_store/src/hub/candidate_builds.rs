//! A closed regression can leave one build disabled when its sibling
//! was repaired on the same ticket. Only the current automatic switch
//! and the most recent landing of its ticket can authorize recovery.

use super::{Command, Policy, Reply, State};
use crate::hub::check_state::{self, Switch};
use crate::{Result, StoreError};
use ignite_core::ids::{CheckName, MachineId};
use ignite_core::protocol::hub::CheckState;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::BuildRepair;
use rusqlite::{Connection, OptionalExtension, params};

fn repair(conn: &Connection, policy: &Policy, check: &CheckName) -> Result<Option<BuildRepair>> {
    if !policy.builds.contains(check.family()) {
        return Ok(None);
    }
    let row = conn
        .query_row(
            "SELECT s.id, json_extract(t.landed,'$.commits[#-1]')
         FROM check_state_changes s JOIN checks c ON c.name=s.check_name
         JOIN tickets t ON t.id=s.ticket
         JOIN regressions r ON r.check_name=c.name AND r.ticket=t.id
         WHERE s.check_name=?1 AND c.state='off' AND s.state='off'
           AND s.id=(SELECT max(id) FROM check_state_changes WHERE check_name=?1)
           AND s.actor='ignite-upkeep' AND s.machine='hub' AND s.previous='on'
           AND s.note LIKE '%upkeep switched it off instead of waiting for its repair.'
           AND r.state='fixed' AND t.status='closed' AND t.landed_at >= s.at
           AND json_extract(t.landed,'$.commits[#-1]') IS NOT NULL",
            [check.as_str()],
            |r| Ok((r.get(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    row.map(|(switch, sha)| {
        Ok(BuildRepair {
            switch,
            landed: super::parse("repair", &sha)?,
        })
    })
    .transpose()
}

pub(super) fn handle(
    tx: &Connection,
    state: &State,
    machine: Option<&MachineId>,
    command: &Command,
    now: Timestamp,
) -> Result<Reply> {
    let mut reply = Reply::default();
    let policy = &state.status.policy;
    match command {
        Command::OffBuilds { checks } => {
            for check in checks {
                if let Some(owed) = repair(tx, policy, check)? {
                    reply.builds.insert(check.clone(), owed);
                }
            }
        }
        Command::BuildPassed {
            platform,
            key,
            repair: expected,
            commit,
        } => {
            state.require_active(commit, *platform)?;
            let Some(started) = state
                .started
                .get(platform)
                .filter(|_| state.attempts.contains_key(platform))
            else {
                return Err(StoreError::Rejected(
                    "missing the candidate attempt for this build".into(),
                ));
            };
            if key.platform.is_some_and(|os| os != *platform)
                || repair(tx, policy, &key.check)?.as_ref() != Some(expected)
            {
                return Err(StoreError::Rejected(
                    "the build switch or its repair changed".into(),
                ));
            }
            if let Some(machine) = machine {
                let platform = key.platform.map_or("", |os| os.as_str());
                let passed = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM results r JOIN check_state_changes s ON s.id=?5
                       JOIN tickets t ON t.id=s.ticket
                       WHERE r.check_name=?1 AND r.hash=?2 AND r.platform=?3
                         AND r.machine=?4 AND r.outcome='pass' AND r.at >= t.landed_at AND r.at>=?6)",
                    params![
                        key.check.as_str(),
                        key.hash.as_str(),
                        platform,
                        machine.as_str(),
                        expected.switch, started.to_string()
                    ],
                    |r| r.get::<_, bool>(0),
                )?;
                if !passed {
                    return Err(StoreError::Rejected(
                        "a fresh build pass has not arrived".into(),
                    ));
                }
            }
            check_state::switch(
                tx,
                &Switch {
                    check: key.check.as_str(),
                    state: CheckState::On,
                    actor: "ignite-upkeep",
                    machine: machine.map_or("hub", MachineId::as_str),
                    ticket: None,
                    note: &format!(
                        "A fresh build at {commit} passed with the repair at {}.",
                        expected.landed
                    ),
                    at: now,
                },
            )?;
        }
        _ => unreachable!(),
    }
    Ok(reply)
}
