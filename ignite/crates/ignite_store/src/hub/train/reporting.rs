use std::collections::{BTreeMap, HashSet};

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::time::{Timestamp, next_pacific_boundary};
use ignite_core::tipround::shared::{
    MAX_OBSTACLES, Policy,
    train::{
        BranchDecision, Disposition, Effect, HubLag, LandingGroup, MissingEvidence, Operation,
        Phase, Pin, PlatformProgress, Record, Report, RoundOutcome, TrainId,
    },
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::{decode, evidence, latest, list, sql_id};
use crate::Result;
use crate::hub::meta;

const HUB_LAG: &str = "train_hub_lag";
const GENERATION_SEEN: &str = "train_generation_seen";

/// When the train's current generation began, as far as the hub can tell. The first generation
/// starts at the cut. A repair, an undo or a change in the required checks starts a later one
/// without recording when, so the first caller to see it keeps the time it saw it. The time
/// survives hub restarts, and a later generation or train replaces it.
pub fn generation_since(conn: &Connection, record: &Record, now: Timestamp) -> Result<Timestamp> {
    if record.pin.generation <= 1 {
        return Ok(record.started_at);
    }
    let current = (record.pin.train, record.pin.generation);
    if let Some((train, generation, since)) =
        meta::get::<(TrainId, u64, Timestamp)>(conn, GENERATION_SEEN)?
        && (train, generation) == current
    {
        return Ok(since);
    }
    meta::put(conn, GENERATION_SEEN, &(current.0, current.1, now))?;
    Ok(now)
}

/// Keep the first observation across release advances, partial catch-up and
/// hub restarts. A later train starts a new interval.
pub fn observe_hub(
    conn: &Connection,
    train: TrainId,
    behind: Option<(Commit, Commit)>,
    now: Timestamp,
) -> Result<()> {
    let previous = meta::get::<(TrainId, HubLag)>(conn, HUB_LAG)?;
    let Some((hub, release)) = behind else {
        if previous.is_some() {
            conn.execute("DELETE FROM meta WHERE key=?1", [HUB_LAG])?;
        }
        return Ok(());
    };
    let since = previous
        .as_ref()
        .filter(|(id, _)| *id == train)
        .map_or(now, |(_, lag)| lag.since);
    let current = (
        train,
        HubLag {
            hub,
            release,
            since,
        },
    );
    if previous.as_ref() != Some(&current) {
        meta::put(conn, HUB_LAG, &current)?;
    }
    Ok(())
}

pub fn report(
    conn: &Connection,
    policy: Option<&Policy>,
    now: Timestamp,
) -> Result<Option<Report>> {
    let settings = policy.and_then(|p| p.train.as_ref());
    let latest = latest(conn)?;
    if latest.is_none() && settings.is_none() {
        return Ok(None);
    }
    let (record, pending_boundary, rollback) = match latest {
        Some(last) => (Some(last.record), last.pending_boundary, last.rollback),
        None => (None, None, None),
    };
    let mut view = Report {
        latest: record,
        hub_lag: None,
        wait_hours: None,
        pending_boundary,
        next_boundary: settings
            .filter(|s| s.interval_hours > 0 && 24_u32.is_multiple_of(s.interval_hours))
            .map(|s| next_pacific_boundary(now, s.interval_hours)),
        rollback,
        progress: Vec::new(),
        missing_evidence: Vec::new(),
        dispositions: Vec::new(),
        verdict_ages: super::super::verdict_ages::stored(conn)?,
        deadline: None,
    };
    if let Some(record) = &view.latest {
        view.dispositions = current_decisions(conn, record.pin.train)?;
        if record.phase != Phase::Complete {
            view.wait_hours = Some(now.seconds_since(record.started_at).max(0.0) / 3600.0);
            view.deadline = settings.and_then(|settings| settings.deadline(record));
            if let Some((id, lag)) = meta::get::<(TrainId, HubLag)>(conn, HUB_LAG)?
                && id == record.pin.train
                && now.seconds_since(lag.since) > 30.0 * 60.0
                && meta::hub_version(conn)?.as_ref() == Some(&lag.hub)
            {
                view.hub_lag = Some(lag);
            }
        }
        let mut rounds = outcomes(conn, &record.pin)?;
        if matches!(record.phase, Phase::Verifying | Phase::Repairing) {
            let reports: BTreeMap<_, _> = evidence(conn, &record.pin)?
                .into_iter()
                .map(|report| (report.platform, report))
                .collect();
            let mut hosts = policy.map_or_else(BTreeMap::new, Policy::train_verifiers);
            for &platform in reports.keys().chain(rounds.keys()) {
                hosts.entry(platform).or_default();
            }
            for (platform, host) in hosts {
                let report = reports.get(&platform);
                let listing_incomplete = report.is_none_or(|r| !r.listing_complete);
                let mut without_verdict = 0;
                let mut missing_examples = Vec::new();
                if let Some(report) = report {
                    let verdicts: HashSet<_> = report.passed.iter().chain(&report.failed).collect();
                    for key in report.required.iter().filter(|key| !verdicts.contains(key)) {
                        without_verdict += 1;
                        if missing_examples.len() < MAX_OBSTACLES {
                            missing_examples.push(key.clone());
                        }
                    }
                }
                let failed = report.map_or(0, |r| r.failed.len());
                view.progress.push(progress(
                    conn,
                    &record.pin,
                    platform,
                    rounds.remove(&platform),
                    without_verdict,
                    now,
                )?);
                if listing_incomplete || without_verdict != 0 || failed != 0 {
                    view.missing_evidence.push(MissingEvidence {
                        platform,
                        host: (!host.is_empty()).then_some(host),
                        listing_incomplete,
                        without_verdict,
                        failed,
                        missing_examples,
                    });
                }
            }
        } else {
            // After verification, showing the last rounds needs no inventory of check keys.
            for (platform, round) in rounds {
                view.progress
                    .push(progress(conn, &record.pin, platform, Some(round), 0, now)?);
            }
        }
    }
    Ok(Some(view))
}

fn outcomes(conn: &Connection, pin: &Pin) -> Result<BTreeMap<Os, RoundOutcome>> {
    let rounds: Vec<RoundOutcome> = list(
        conn,
        "SELECT outcome_json FROM train_rounds WHERE train=?1 AND generation=?2",
        params![sql_id(pin.train.0)?, sql_id(pin.generation)?],
    )?;
    Ok(rounds.into_iter().map(|r| (r.platform, r)).collect())
}

fn progress(
    conn: &Connection,
    pin: &Pin,
    platform: Os,
    last_round: Option<RoundOutcome>,
    remaining: usize,
    now: Timestamp,
) -> Result<PlatformProgress> {
    let (last, rate) = conn.query_row(
        "SELECT max(at), coalesce(sum(gained) FILTER (WHERE at > ?4), 0)
         FROM train_verdict_gains
         WHERE train=?1 AND generation=?2 AND platform=?3 AND at<=?5",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            platform.as_str(),
            now.plus_seconds(-3600.0).to_string(),
            now.to_string()
        ],
        |row| {
            Ok((
                row.get::<_, Option<String>>(0)?,
                row.get::<_, i64>(1)? as usize,
            ))
        },
    )?;
    let counts = conn
        .query_row(
            "SELECT required, passed, json_array_length(failed_json), deferred
             FROM train_evidence_counts WHERE train=?1 AND generation=?2 AND platform=?3",
            params![
                sql_id(pin.train.0)?,
                sql_id(pin.generation)?,
                platform.as_str()
            ],
            |row| {
                Ok([
                    row.get::<_, i64>(0)? as usize,
                    row.get::<_, i64>(1)? as usize,
                    row.get::<_, i64>(2)? as usize,
                    row.get::<_, i64>(3)? as usize,
                ])
            },
        )
        .optional()?
        .unwrap_or_default();
    let [required, passed, failed, deferred] = counts;
    Ok(PlatformProgress {
        platform,
        required,
        passed,
        failed,
        deferred,
        last_round,
        verdicts_at: last
            .map(|at| super::parse("last train verdict", &at))
            .transpose()?,
        posted_at: super::partial::posted_at(conn, pin, platform)?,
        verdicts_per_hour: rate,
        estimated_finish: (remaining > 0 && rate > 0)
            .then(|| now.plus_seconds(3600.0 * remaining as f64 / rate as f64)),
    })
}

pub(super) fn current_decisions(conn: &Connection, id: TrainId) -> Result<Vec<BranchDecision>> {
    let mut stmt = conn.prepare(
        "SELECT disposition_json, excluded FROM train_dispositions d
         WHERE (excluded OR train=?1 OR json_type(disposition_json, '$.staging.adaptation')='text')
           AND NOT EXISTS (SELECT 1 FROM train_dispositions newer
                           WHERE newer.source=d.source AND newer.train>d.train)
         ORDER BY source",
    )?;
    let mut rows = stmt.query([sql_id(id.0)?])?;
    let mut entries = Vec::new();
    while let Some(row) = rows.next()? {
        let excluded = row.get(1)?;
        let disposition: Disposition = decode(&row.get::<_, String>(0)?)?;
        entries.push(BranchDecision {
            disposition,
            excluded,
        });
    }
    Ok(entries)
}

#[derive(Serialize, Deserialize)]
pub struct Shipment {
    pub train: TrainId,
    pub at: Timestamp,
    pub head: Commit,
    pub decisions: Vec<BranchDecision>,
}

pub struct DeliveryHistory {
    pub groups: BTreeMap<TrainId, (Timestamp, Vec<LandingGroup>)>,
    pub shipments: Vec<Shipment>,
    pub dispositions: Vec<Disposition>,
    pub reconciliations: Vec<(Commit, Timestamp)>,
}

pub fn delivery_history(conn: &Connection) -> Result<DeliveryHistory> {
    let mut query = conn.prepare(
        "SELECT r.id, json_extract(r.record_json, '$.started_at'), g.group_json
         FROM train_records r JOIN train_groups g ON g.train=r.id ORDER BY r.id, g.position",
    )?;
    let mut rows = query.query([])?;
    let mut groups = BTreeMap::<_, (_, Vec<_>)>::new();
    while let Some(row) = rows.next()? {
        let id = TrainId(row.get::<_, i64>(0)? as u64);
        let started = super::parse("train start", &row.get::<_, String>(1)?)?;
        let group = decode(&row.get::<_, String>(2)?)?;
        groups
            .entry(id)
            .or_insert_with(|| (started, Vec::new()))
            .1
            .push(group);
    }
    let shipments = list(
        conn,
        "SELECT json_extract(effect_json, '$.shipment') FROM train_effects
         WHERE operation=?1 AND json_type(effect_json, '$.shipment')='object' ORDER BY train",
        [super::json(&Operation::Promote)?],
    )?;
    let reconciliations: Vec<Effect> = list(
        conn,
        "SELECT effect_json FROM train_effects WHERE operation=?1
         AND json_extract(effect_json, '$.finalized_at') IS NOT NULL",
        params![super::json(&Operation::Reconcile)?],
    )?;
    Ok(DeliveryHistory {
        groups,
        shipments,
        dispositions: list(
            conn,
            "SELECT disposition_json FROM train_dispositions ORDER BY train, source",
            [],
        )?,
        reconciliations: reconciliations
            .into_iter()
            .filter(|e| {
                e.intent.expected_ref.as_ref() != Some(&e.intent.target)
                    && e.observed.as_ref().and_then(|o| o.remote.as_ref()) == Some(&e.intent.target)
            })
            .filter_map(|e| Some((e.intent.target, e.finalized_at?)))
            .collect(),
    })
}
