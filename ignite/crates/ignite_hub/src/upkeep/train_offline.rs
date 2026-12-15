//! Whether the active release train is waiting for a verifier that is offline.
//!
//! A train in its verifying phase cannot move until every host in its roster
//! (`Policy::train_verifiers`) reports complete evidence. While one of those hosts is
//! off, asleep or silent, the wait says nothing about the train's own health, so the
//! landings freeze holds off until the host is back. (The six-hour stall ticket already
//! holds off: upkeep files a repair for the unavailable verifier, and an owned train is
//! not escalated.)

use std::collections::HashSet;

use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Evidence, Phase};
use ignite_store::Result;
use ignite_store::hub::{candidate_round, fleet, fleet_settings, train};
use rusqlite::Connection;

/// The name of an offline host the active train still needs evidence from, if any.
pub(super) fn waiting_host(conn: &Connection, now: Timestamp) -> Result<Option<String>> {
    let Some(record) = train::status(conn)?
        .active
        .filter(|r| r.phase == Phase::Verifying)
    else {
        return Ok(None);
    };
    let Some(policy) = candidate_round::policy(conn)? else {
        return Ok(None);
    };
    let evidence = train::evidence(conn, &record.pin)?;
    let machines = fleet::machines(conn)?;
    let settings = fleet_settings::settings(conn)?;
    let stuck = fleet_settings::storage_stuck_map(conn)?;
    for (platform, host) in policy.train_verifiers() {
        if evidence
            .iter()
            .any(|e| e.platform == platform && complete(e))
        {
            continue;
        }
        let online = machines.iter().any(|machine| {
            machine.name.eq_ignore_ascii_case(&host)
                && machine.os == platform.as_str()
                && fleet_settings::machine_online_and_active(machine, &settings, &stuck, now)
        });
        if !online {
            return Ok(Some(host));
        }
    }
    Ok(None)
}

fn complete(evidence: &Evidence) -> bool {
    let verdicts: HashSet<_> = evidence.passed.iter().chain(&evidence.failed).collect();
    evidence.listing_complete && evidence.required.iter().all(|key| verdicts.contains(key))
}
