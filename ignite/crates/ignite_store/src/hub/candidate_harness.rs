//! An advisory can only describe an exact failure in the current verifier
//! attempt. Earlier evidence remains readable after a retry but loses authority.
use super::{Commit, Connection, Os, Result, ResultKey, State, StoreError, Timestamp, params};
use ignite_core::tipround::shared::Harness;
use std::collections::HashSet;

fn attempt(serial: u64) -> Result<i64> {
    i64::try_from(serial).map_err(|e| StoreError::Invalid(e.to_string()))
}

pub(super) fn exchange(
    conn: &Connection,
    state: &State,
    pin: &Commit,
    os: Os,
    faults: &[Harness],
    now: Timestamp,
) -> Result<Vec<ResultKey>> {
    let mut insert=conn.prepare_cached("INSERT OR IGNORE INTO harness_advisories(prefix,platform,attempt,key_json,detail,at) VALUES(?1,?2,?3,?4,?5,?6)")?;
    for fault in faults {
        let policy = &state.status.policy;
        let name = &fault.key.check;
        if fault.detail.trim().is_empty()
            || fault.detail.len() > 2048
            || fault.key.platform.is_some_and(|p| p != os)
            || !policy.advisory_families.contains(name.family())
            || policy.builds.contains(name.family())
            || policy
                .protected
                .as_ref()
                .is_none_or(|set| set.contains(name.as_str()) || set.contains(name.family()))
        {
            return Err(StoreError::Rejected(format!(
                "cannot defer {name} as a harness advisory"
            )));
        }
        let serial = state
            .attempts
            .get(&os)
            .ok_or_else(|| StoreError::Rejected("no current attempt".into()))?;
        let key =
            serde_json::to_string(&fault.key).map_err(|e| StoreError::Invalid(e.to_string()))?;
        insert.execute(params![
            pin.as_str(),
            os.as_str(),
            attempt(*serial)?,
            key,
            fault.detail,
            now.to_string()
        ])?;
    }
    let mut lookup = conn.prepare_cached(
        "SELECT key_json FROM harness_advisories WHERE prefix=?1 AND platform=?2 AND attempt=?3",
    )?;
    let mut found = Vec::new();
    for (platform, serial) in &state.attempts {
        for row in lookup.query_map(
            params![pin.as_str(), platform.as_str(), attempt(*serial)?],
            |r| r.get::<_, String>(0),
        )? {
            let key: ResultKey =
                serde_json::from_str(&row?).map_err(|e| StoreError::Invalid(e.to_string()))?;
            if state
                .status
                .policy
                .advisory_families
                .contains(key.check.family())
            {
                found.push(key);
            }
        }
    }
    Ok(found)
}

pub(super) fn confirm_uncached(state: &State, uncached: &[ResultKey]) -> Result<()> {
    // A peer that reported `Blocked` only because it lacked listings or budget on its own
    // machine leaves `pin_failed` false, so another canonical host that verified every check
    // may still confirm and promote the pin. A peer failure or broken build sets `pin_failed`.
    if state.pin_failed
        || uncached.iter().any(|key| {
            !state
                .uncached_passes
                .values()
                .any(|passed| passed.contains(key))
        })
    {
        return Err(StoreError::Rejected(
            "candidate results changed before promotion".into(),
        ));
    }
    Ok(())
}

pub(super) fn confirm(
    conn: &Connection,
    state: &State,
    pin: &Commit,
    os: Os,
    nightly: &[ResultKey],
    advisories: &[ResultKey],
) -> Result<()> {
    let policy = &state.status.policy;
    let available: HashSet<_> = exchange(conn, state, pin, os, &[], Timestamp::EPOCH)?
        .into_iter()
        .collect();
    let rotation: HashSet<_> = crate::hub::tip_coverage::rotation::select(
        conn,
        policy,
        pin,
        state.last_master.as_ref(),
        os,
        &[],
    )?
    .into_iter()
    .collect();
    if !state.attempts.contains_key(&os)
        || advisories.iter().any(|k| !available.contains(k))
        || nightly.iter().any(|k| !rotation.contains(k))
    {
        return Err(StoreError::Rejected(
            "the candidate exceptions expired".into(),
        ));
    }
    let mut fail=conn.prepare_cached("SELECT EXISTS(SELECT 1 FROM results WHERE check_name=?1 AND hash=?2 AND platform=?3 AND outcome='fail')")?;
    for key in nightly.iter().chain(advisories) {
        if !policy.rotation.contains(key.check.family())
            || policy.protected.as_ref().is_none_or(|names| {
                names.contains(key.check.family()) || names.contains(key.check.as_str())
            })
            || fail.query_row(
                params![
                    key.check.as_str(),
                    key.hash.as_str(),
                    key.platform.map_or("", Os::as_str)
                ],
                |r| r.get::<_, bool>(0),
            )?
        {
            return Err(StoreError::Rejected(format!(
                "{} still requires confirmation",
                key.check
            )));
        }
    }
    Ok(())
}
