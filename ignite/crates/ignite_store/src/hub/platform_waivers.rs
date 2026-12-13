//! A missing native proof can be acknowledged only by the operator, while
//! its reviewed host is offline. Keep each grant and each actual use distinct.

use crate::hub::{candidate_round, fleet, fleet_settings, results};
use crate::{Result, StoreError};
use ignite_core::config::Os;
use ignite_core::ids::{Commit, MachineId};
use ignite_core::protocol::Outcome;
use ignite_core::time::Timestamp;
use ignite_core::tipround::waiver::{Change, Missing, PlatformWaiver};
use rusqlite::{Connection, TransactionBehavior, params};

fn reject(message: &str) -> StoreError {
    StoreError::Rejected(message.to_owned())
}

/// A portable check never owes a separate native result. A nightly cloud
/// assignment cannot excuse a missing candidate check either.
fn owner(
    conn: &Connection,
    platform: Os,
    scope: &str,
    now: Timestamp,
) -> Result<Option<(String, bool)>> {
    let Some(policy) = candidate_round::policy(conn)?.filter(|p| p.candidate.enabled) else {
        return Ok(None);
    };
    let (host, scheduled) = if policy
        .native
        .get(scope)
        .is_some_and(|list| list.contains(&platform))
    {
        (
            policy.candidate.canonical_hosts.get(&platform).cloned(),
            false,
        )
    } else {
        let host = super::native::active(conn)?
            .into_iter()
            .map(|c| c.schedule)
            .find(|s| s.platform == platform && s.family == scope && !s.cloud)
            .and_then(|s| s.host);
        (host, true)
    };
    let Some(host) = host else {
        return Ok(None);
    };
    let settings = fleet_settings::settings(conn)?;
    let stuck = fleet_settings::storage_stuck_map(conn)?;
    Ok(fleet::machines(conn)?
        .iter()
        .any(|m| {
            m.os == platform.as_str()
                && m.name.eq_ignore_ascii_case(&host)
                && !fleet_settings::machine_online_and_active(m, &settings, &stuck, now)
        })
        .then_some((host, scheduled)))
}

/// Expired grants remain in the audit history but cannot authorize new work.
pub fn active(conn: &Connection, now: Timestamp) -> Result<Vec<PlatformWaiver>> {
    if !conn.table_exists(None, "platform_waivers")? {
        return Ok(Vec::new());
    }
    let mut read = conn.prepare_cached("SELECT id, grant_json FROM platform_waivers WHERE cleared_at IS NULL AND expires_at >= ?1 ORDER BY expires_at")?;
    let mut rows = read.query([now.plus_seconds(-1.0).to_string()])?;
    let mut grants = Vec::new();
    while let Some(row) = rows.next()? {
        let mut grant: PlatformWaiver = serde_json::from_str(&row.get::<_, String>(1)?)
            .map_err(|e| StoreError::Invalid(e.to_string()))?;
        grant.id = row.get(0)?;
        if now < grant.expires_at {
            grants.push(grant);
        }
    }
    Ok(grants)
}

/// Only candidate obligations can reach a candidate verifier.
pub fn available(conn: &Connection, now: Timestamp) -> Result<Vec<PlatformWaiver>> {
    let mut grants = Vec::new();
    for grant in active(conn, now)? {
        if !grant.scheduled
            && owner(conn, grant.platform, &grant.scope, now)?
                .is_some_and(|(host, scheduled)| !scheduled && host == grant.host)
        {
            grants.push(grant);
        }
    }
    Ok(grants)
}

pub fn change(
    conn: &mut Connection,
    update: &Change,
    actor: &str,
    now: Timestamp,
) -> Result<Option<PlatformWaiver>> {
    if fleet_settings::is_worker_actor(actor) {
        return Err(reject("only a person may grant or clear a platform waiver"));
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if update.scope.trim().is_empty() || update.scope.contains('*') || actor.trim().is_empty() {
        return Err(reject("a waiver needs one exact family name and a writer"));
    }
    tx.execute("UPDATE platform_waivers SET cleared_at=?1, cleared_by=?2 WHERE platform=?3 AND scope=?4 AND cleared_at IS NULL AND expires_at>?1",
        params![now.to_string(),actor,update.platform.as_str(),update.scope])?;
    if update.clear {
        if update.hours.is_some() || update.reason.is_some() {
            return Err(reject("clear takes a platform and scope only"));
        }
        tx.commit()?;
        return Ok(None);
    }
    let hours = update
        .hours
        .filter(|&n| n > 0)
        .ok_or_else(|| reject("a waiver needs positive hours"))?;
    let reason = update
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 2048)
        .ok_or_else(|| reject("describe the missing proof in 1 to 2048 bytes"))?;
    let (host, scheduled) = owner(&tx, update.platform, &update.scope, now)?
        .ok_or_else(|| reject("this scope has no offline required host on that platform"))?;
    let mut grant = PlatformWaiver {
        id: 0,
        platform: update.platform,
        scope: update.scope.clone(),
        host,
        scheduled,
        expires_at: now.plus_seconds(f64::from(hours) * 3600.0),
        missing_proof: reason.to_owned(),
        actor: actor.to_owned(),
    };
    let json = serde_json::to_string(&grant).map_err(|e| StoreError::Invalid(e.to_string()))?;
    tx.execute("INSERT INTO platform_waivers(platform,scope,grant_json,granted_at,expires_at) VALUES(?1,?2,?3,?4,?5)",
        params![grant.platform.as_str(), grant.scope,json,now.to_string(),grant.expires_at.to_string()])?;
    grant.id = tx.last_insert_rowid();
    tx.commit()?;
    Ok(Some(grant))
}

/// Called inside the attempt's final confirmation transaction. A replacement
/// grant has a different ID, even for the same scope and expiration.
pub(crate) fn confirm(
    conn: &Connection,
    machine: Option<&MachineId>,
    pin: &Commit,
    local: Os,
    missing: &[Missing],
    now: Timestamp,
) -> Result<i64> {
    let machine = machine.ok_or_else(|| reject("missing verifier identity"))?;
    let grants = available(conn, now)?;
    let mut recheck = Vec::new();
    for item in missing {
        if item.platform == local
            || !grants.iter().any(|g| {
                g.id == item.grant && g.platform == item.platform && g.scope == item.family
            })
        {
            return Err(reject(
                "a required native waiver expired, changed or no longer applies",
            ));
        }
        if let Some(key) = &item.key {
            if key.platform != Some(item.platform) || key.check.family() != item.family {
                return Err(reject("the waived result does not match its scope"));
            }
            recheck.push(key.clone());
        }
    }
    if results::lookup(conn, &recheck, now)?
        .iter()
        .flatten()
        .any(|hit| hit.outcome != Outcome::Incomplete)
    {
        return Err(reject("fresh native evidence arrived before promotion"));
    }
    let evidence =
        serde_json::to_string(missing).map_err(|e| StoreError::Invalid(e.to_string()))?;
    conn.execute("INSERT INTO waiver_confirmations(prefix_sha,machine,evidence,confirmed_at) VALUES(?1,?2,?3,?4)",
        params![pin.as_str(),machine.as_str(),evidence,now.to_string()])?;
    Ok(conn.last_insert_rowid())
}

pub(crate) fn promoted(
    conn: &Connection,
    machine: &MachineId,
    prefix: &Commit,
    receipt: i64,
) -> Result<()> {
    if !conn.query_row("SELECT EXISTS(SELECT 1 FROM waiver_confirmations WHERE id=?1 AND prefix_sha=?2 AND machine=?3)",
        params![receipt,prefix.as_str(),machine.as_str()], |row| row.get::<_,bool>(0))? {
        return Err(reject("unknown waiver confirmation for this verified prefix"));
    }
    conn.execute(
        "INSERT OR IGNORE INTO waived_promotions(prefix_sha,confirmation) VALUES(?1,?2)",
        params![prefix.as_str(), receipt],
    )?;
    Ok(())
}
