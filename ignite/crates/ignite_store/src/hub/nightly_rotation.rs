//! Only a promoted prefix can produce a nightly assignment. A new prefix
//! cannot interrupt an in-progress assignment or delay an overdue one.
use super::{Commit, Connection, Os, Result, ResultKey, StoreError, Timestamp, native, params};
use crate::hub::candidate_round;
use ignite_core::tipround::{
    native::{Coverage, Schedule},
    shared::Policy,
};
use std::collections::{BTreeMap, BTreeSet};

/// A stricter candidate policy stops new deferrals. Only a committed
/// change to the schedule can withdraw work from a promoted prefix.
pub(crate) fn publish(
    conn: &Connection,
    policy: &Policy,
    schedules: &[Schedule],
    rotations: &BTreeSet<String>,
    now: Timestamp,
) -> Result<()> {
    if !policy.candidate.enabled {
        return native::publish(conn, &[], now);
    }
    let mut next = schedules.to_vec();
    if !rotations.is_empty() {
        for row in native::active(conn)? {
            let schedule = row.schedule;
            if row.rotation
                && rotations.contains(&schedule.family)
                && policy.candidate.canonical_hosts.get(&schedule.platform)
                    == schedule.host.as_ref()
            {
                next.push(schedule);
            }
        }
    }
    native::publish(conn, &next, now)
}

pub(crate) fn select(
    conn: &Connection,
    policy: &Policy,
    pin: &Commit,
    last_master: Option<&Commit>,
    os: Os,
    checks: &[ResultKey],
) -> Result<Vec<ResultKey>> {
    if policy.rotation.is_empty() {
        if checks.is_empty() {
            return Ok(Vec::new());
        }
        return Err(StoreError::Rejected("family shares are disabled".into()));
    }
    let mut by_family = BTreeMap::new();
    for key in checks {
        let family = key.check.family();
        if !policy.rotation.contains(family)
            || policy.builds.contains(family)
            || key.platform.is_some_and(|p| p != os)
            || policy
                .protected
                .as_ref()
                .is_none_or(|names| names.contains(family) || names.contains(key.check.as_str()))
        {
            return Err(StoreError::Rejected(format!(
                "{} must remain in the candidate",
                key.check
            )));
        }
        by_family.entry(family).or_insert_with(Vec::new).push(key);
    }
    // Only a live pin can select. Keep its retries and a promotion whose
    // report may still be in flight. Each schedule needs the newest due
    // selection and any earlier target that a verifier is still running.
    conn.execute(
        "DELETE FROM nightly_rotation AS old
         WHERE prefix<>?1 AND prefix<>coalesce(?2,'')
           AND NOT EXISTS (
               SELECT 1 FROM native_coverage n WHERE n.active=1
               AND n.family=old.family AND n.platform=old.platform
               AND json_extract(n.snapshot,'$.target')=old.prefix)
           AND (old.promoted_at IS NULL OR old.prefix<>(
               SELECT prefix FROM nightly_rotation
               WHERE family=old.family AND platform=old.platform AND promoted_at IS NOT NULL
               ORDER BY promoted_at DESC, rowid DESC LIMIT 1))",
        params![pin.as_str(), last_master.map(Commit::as_str)],
    )?;
    for (family, keys) in by_family {
        let json = serde_json::to_string(&keys).map_err(|e| StoreError::Invalid(e.to_string()))?;
        conn.execute("INSERT OR IGNORE INTO nightly_rotation(prefix,family,platform,keys_json) VALUES(?1,?2,?3,?4)",
            params![pin.as_str(),family,os.as_str(),json])?;
    }
    // A retry can warm the cache but cannot select another slice.
    let mut query =
        conn.prepare_cached("SELECT keys_json FROM nightly_rotation WHERE prefix=?1")?;
    let mut after = Vec::new();
    for row in query.query_map([pin.as_str()], |r| r.get::<_, String>(0))? {
        after.extend(decode(&row?)?);
    }
    Ok(after)
}

fn decode(text: &str) -> Result<Vec<ResultKey>> {
    serde_json::from_str(text).map_err(|e| StoreError::Invalid(e.to_string()))
}

pub(crate) fn promoted(conn: &Connection, pin: &Commit, now: Timestamp) -> Result<()> {
    let Some(policy) =
        candidate_round::policy(conn)?.filter(|p| p.candidate.enabled && !p.rotation.is_empty())
    else {
        return Ok(());
    };
    if conn.execute(
        "UPDATE nightly_rotation SET promoted_at=?2 WHERE prefix=?1 AND promoted_at IS NULL",
        params![pin.as_str(), now.to_string()],
    )? == 0
    {
        return Ok(());
    }
    let rows = native::active(conn)?;
    let mut query =
        conn.prepare_cached("SELECT family, platform FROM nightly_rotation WHERE prefix=?1")?;
    for row in query.query_map([pin.as_str()], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (family, owner) = row?;
        let Some((&platform, host)) = policy
            .candidate
            .canonical_hosts
            .iter()
            .find(|(p, _)| p.as_str() == owner)
        else {
            continue;
        };
        if !policy.rotation.contains(&family)
            || rows
                .iter()
                .any(|r| r.schedule.family == family && r.schedule.platform == platform)
        {
            continue;
        }
        let mut coverage = Coverage::new(
            Schedule {
                family,
                platform,
                host: Some(host.clone()),
                hours: 24,
                cloud: false,
                reserved: false,
                cpu_minutes: None,
            },
            now,
        );
        coverage.rotation = true;
        native::save(conn, &coverage)?;
    }
    Ok(())
}

/// Only an exact, complete assignment supplies evidence. A skipped day can
/// delay a run. A longer gap cannot establish continuous rotation.
pub(crate) fn completed(
    conn: &Connection,
    row: &Coverage,
    total: u32,
    now: Timestamp,
) -> Result<()> {
    let Some(target) = row.target.as_ref() else {
        return Ok(());
    };
    conn.execute(
        "INSERT INTO nightly_streak(check_name,first_pass,last_pass)
        SELECT DISTINCT json_extract(k.value,'$.check'),?4,?4
        FROM nightly_rotation r,json_each(r.keys_json) k
        WHERE r.prefix=?1 AND r.family=?2 AND r.platform=?3 AND r.promoted_at IS NOT NULL
          AND json_array_length(r.keys_json)=?5
        ON CONFLICT(check_name) DO UPDATE SET
            first_pass=CASE WHEN last_pass<?6 THEN ?4 ELSE first_pass END,last_pass=?4",
        params![
            target.as_str(),
            row.schedule.family,
            row.schedule.platform.as_str(),
            now.to_string(),
            total,
            now.plus_seconds(-2. * 86400.).to_string()
        ],
    )?;
    Ok(())
}

pub(crate) fn assign(conn: &Connection, row: &mut Coverage) -> Result<()> {
    let (prefix,json)=conn.query_row(
        "SELECT prefix,keys_json FROM nightly_rotation WHERE family=?1 AND platform=?2 AND promoted_at IS NOT NULL AND (?3 IS NULL OR prefix=?3) ORDER BY promoted_at DESC, rowid DESC LIMIT 1",
        params![row.schedule.family,row.schedule.platform.as_str(),row.target.as_ref().map(Commit::as_str)],
        |r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?;
    row.target = Some(Commit::new(prefix).map_err(|e| StoreError::Invalid(e.to_string()))?);
    row.selected = decode(&json)?.into_iter().map(|k| k.check).collect();
    Ok(())
}

#[test]
fn weekly_evidence_requires_real_contiguous_runs_and_resets_on_failure() {
    use crate::hub::{check_run_days, open_in_memory};
    let mut conn = open_in_memory().unwrap();
    let start = Timestamp::EPOCH;
    let mut row = Coverage::new(
        Schedule {
            family: "unit".into(),
            platform: Os::Linux,
            host: Some("host".into()),
            hours: 24,
            cloud: false,
            reserved: false,
            cpu_minutes: None,
        },
        start,
    );
    row.target = Some("aaaa".parse().unwrap());
    conn.execute(
        "INSERT INTO nightly_rotation VALUES('aaaa','unit','linux',?1,?2)",
        params![r#"[{"check":"unit:new","hash":"abcd"}]"#, start.to_string()],
    )
    .unwrap();
    let read = |conn: &Connection| -> Option<String> {
        conn.query_row("SELECT min(first_pass) FROM nightly_streak", [], |r| {
            r.get(0)
        })
        .unwrap()
    };
    completed(&conn, &row, 2, start).unwrap();
    assert_eq!(read(&conn), None);
    for day in 0..=60 {
        completed(&conn, &row, 1, start.plus_seconds(f64::from(day) * 86400.)).unwrap();
    }
    assert_eq!(read(&conn), Some(start.to_string()));
    let later = start.plus_seconds(64. * 86400.);
    completed(&conn, &row, 1, later).unwrap();
    assert_eq!(read(&conn), Some(later.to_string()));
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    check_run_days::count(&tx, "unit:new", None, true, 1., later).unwrap();
    tx.commit().unwrap();
    assert_eq!(read(&conn), None);
}
