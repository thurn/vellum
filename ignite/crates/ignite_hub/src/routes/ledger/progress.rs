//! Product credit belongs to a planned acceptance, even when several tickets
//! deliver it. Legacy promotion lists and finalized train shipments prove delivery.
//! Neither a timestamp nor a successful staging gate proves membership.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::{time::Timestamp, tipround::shared::train::Report};
use ignite_store::Result as StoreResult;
use ignite_store::hub::{candidate_round, train as train_store};
use rusqlite::{Connection, Row, params};
use serde_json::{Value, json};

use super::{Lines, Period, Spend, Ticket, Tickets};

mod train;

const WEEK: f64 = 7.0 * 24.0 * 3600.0;

/// Current delivery, plus the delivery preceding each revert. A retry after a
/// revert restores credit at its original time. It cannot earn a second unit.
pub(super) const DELIVERIES: &str = "
    SELECT id, acceptance_id, json_extract(landed,'$.commits'),
           json_type(metadata,'$.reverted') = 'object', NULL,
           type IN ('epic','milestone') OR (status='closed' AND landed_at IS NULL AND EXISTS (
             SELECT 1 FROM tickets child WHERE child.parent = t.id AND child.acceptance_id=t.acceptance_id
           )), coalesce(r.accepted_at, t.landed_at)
    FROM tickets t LEFT JOIN candidate_receipts r
      ON r.commit_sha=json_extract(t.landed,'$.commits[#-1]')
    WHERE type != 'meta' AND (acceptance_id IS NOT NULL OR landed_at IS NOT NULL)
    UNION ALL
    SELECT r.ticket, t.acceptance_id, json_extract(h.change,'$.landed[1].commits'),
           1, r.reverted_at, 0, NULL
    FROM landing_recoveries r
    JOIN tickets t ON t.id = r.ticket
    JOIN history h ON h.ticket = r.ticket AND json_extract(h.change,'$.landed_at[1]') = r.previous_landed_at";

pub(super) const PROMOTIONS: &str =
    "SELECT p.commit_sha, p.promoted_at, p.product, w.prefix_sha, p.prefix_sha
    FROM promoted_commits p LEFT JOIN waived_promotions w ON w.prefix_sha=p.prefix_sha";
const LEGACY_PROMOTIONS: &str =
    "SELECT commit_sha, promoted_at, product, NULL, prefix_sha FROM promoted_commits";

/// Windows can overlap across machines. Count their union once, including time
/// waiting for checks, a queue or a freeze. A parked worker with only idle or
/// person segments contributes nothing. Active claims cover work that has not
/// sent a spend window yet.
pub(super) const STAFFED: &str = "
    SELECT start, end, data FROM ticket_spend
    WHERE julianday(end) > julianday(?1, ?2) AND julianday(start) < julianday(?1)
    UNION ALL
    SELECT coalesce((SELECT max(end) FROM ticket_spend s
                      WHERE s.ticket=t.id AND s.end > t.claimed_at), t.claimed_at),
           coalesce(t.landed_at,t.closed_at,?1), NULL
    FROM tickets t WHERE t.claimed_at IS NOT NULL
      AND (t.status='in_progress' OR t.landed_at IS NOT NULL)
      AND julianday(coalesce(t.landed_at,t.closed_at,?1)) > julianday(?1,?2)";

pub(super) const ESCAPES: &str = "
    SELECT r.first_bad, t.created_at, 'regression'
    FROM regressions r JOIN tickets t ON t.id=r.ticket
    UNION ALL
    SELECT json_extract(metadata,'$.bug_report.commit'), created_at, 'player'
    FROM tickets WHERE json_type(metadata,'$.bug_report.commit')='text'
    UNION ALL
    SELECT json_extract(metadata,'$.audit.commit'), created_at, 'audit'
    FROM tickets WHERE json_type(metadata,'$.audit.commit')='text'
    UNION ALL
    SELECT json_extract(metadata,'$.exploration.commit'), created_at, 'exploration'
    FROM tickets WHERE json_type(metadata,'$.exploration.commit')='text'";

fn time(text: &str) -> rusqlite::Result<Timestamp> {
    Timestamp::parse(text).map_err(|_| rusqlite::Error::InvalidQuery)
}

fn optional_time(row: &Row<'_>, column: usize) -> rusqlite::Result<Option<Timestamp>> {
    row.get::<_, Option<String>>(column)?
        .map(|s| time(&s))
        .transpose()
}

fn staffed(
    conn: &Connection,
    period: &Period,
    start: Timestamp,
    now: Timestamp,
) -> rusqlite::Result<f64> {
    let mut stmt = conn.prepare(STAFFED)?;
    let mut rows = stmt.query(params![period.now, period.since])?;
    let mut spans = Vec::new();
    while let Some(row) = rows.next()? {
        let from = time(&row.get::<_, String>(0)?)?;
        let to = time(&row.get::<_, String>(1)?)?.min(now);
        let window: Value = row
            .get::<_, Option<String>>(2)?
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let mut at = from;
        for segment in window["time"].as_array().into_iter().flatten() {
            let (Some(group), Some(seconds)) = (segment["g"].as_str(), segment["s"].as_f64())
            else {
                continue;
            };
            if seconds <= 0.0 || group.is_empty() {
                continue;
            }
            if let Some(offset) = segment["t"].as_f64() {
                at = from.plus_seconds(offset.max(0.0));
            }
            let until = at.plus_seconds(seconds).min(to);
            if !matches!(group, "person" | "idle" | "parked") {
                spans.push((at, until));
            }
            at = until;
        }
        if at == from {
            spans.push((from, to));
        }
    }
    spans.sort_unstable();
    let mut through = start;
    let mut hours = 0.0;
    for (from, to) in spans {
        if to > through.max(from) {
            hours += to.seconds_since(through.max(from)) / 3600.0;
            through = to;
        }
    }
    Ok(hours)
}

#[derive(Default)]
struct Member {
    intervals: Vec<(Timestamp, Option<Timestamp>)>,
    current: bool,
    commits: BTreeSet<String>,
    pending_since: Option<Timestamp>,
}

#[derive(Default)]
struct Acceptance {
    members: BTreeMap<String, Member>,
    weights: BTreeMap<String, u32>,
    product: bool,
}

impl Acceptance {
    /// A split cannot be complete in a prefix where a previous piece has
    /// already been reverted. Only the start of a delivery can complete it.
    fn first_complete(&self) -> Option<Timestamp> {
        self.members
            .values()
            .flat_map(|member| member.intervals.iter().map(|(start, _)| *start))
            .filter(|at| {
                self.members.values().all(|member| {
                    member
                        .intervals
                        .iter()
                        .any(|(from, until)| from <= at && until.is_none_or(|end| *at < end))
                })
            })
            .min()
    }
}

struct Promotion {
    at: Timestamp,
    product: Option<bool>,
    waived: bool,
    prefix: String,
}

#[derive(Default)]
struct Work {
    groups: BTreeMap<String, Acceptance>,
    raw: BTreeSet<String>,
    waived: BTreeSet<String>,
    unknown: usize,
}

impl Work {
    fn legacy_commit(&mut self, sha: &str, proof: &Promotion, start: Timestamp, now: Timestamp) {
        if proof.product == Some(true) && (start..=now).contains(&proof.at) {
            let commits = if proof.waived {
                &mut self.waived
            } else {
                &mut self.raw
            };
            commits.insert(sha.to_owned());
        }
    }
}

fn collect(
    conn: &Connection,
    tickets: &Tickets,
    start: Timestamp,
    now: Timestamp,
    train: &train::History,
    track_pending: bool,
) -> rusqlite::Result<Work> {
    let promotions = promotion_rows(conn)?;
    let mut work = Work::default();
    let mut stmt = conn.prepare(DELIVERIES)?;
    let mut rows = stmt.query([])?;
    let by_id: BTreeMap<_, _> = tickets
        .all
        .iter()
        .filter(|t| qualifies(tickets, t))
        .map(|t| (t.id.as_str(), t))
        .collect();
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let Some(ticket) = by_id.get(id.as_str()) else {
            continue;
        };
        let acceptance: Option<String> = row.get(1)?;
        let commits: Vec<String> = row
            .get::<_, Option<String>>(2)?
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let revoked = row.get::<_, Option<bool>>(3)?.unwrap_or(false);
        let legacy_end = optional_time(row, 4)?;
        let landing = commits.last().and_then(|sha| train.landings.get(sha));
        let product_proof = |sha: &String| {
            promotions.get(sha).filter(|proof| {
                landing.is_none_or(|l| proof.at < l.first_cut)
                    && train.copies.get(sha).is_none_or(|cut| proof.at < *cut)
                    && !train.train_prefixes.contains(&proof.prefix)
            })
        };
        let proofs: Vec<_> = commits.iter().filter_map(product_proof).collect();
        if proofs.is_empty()
            && !commits.is_empty()
            && commits.iter().all(|sha| train.copies.contains_key(sha))
        {
            continue;
        }
        if landing.is_none()
            && legacy_end.is_none()
            && ticket.in_period.landed
            && (acceptance.is_none()
                || commits.is_empty()
                || commits.len() != proofs.len()
                || proofs.iter().any(|p| p.product.is_none()))
        {
            work.unknown += 1;
        }
        for sha in &commits {
            if let Some(proof) = product_proof(sha) {
                work.legacy_commit(sha, proof, start, now);
            }
        }
        let Some(key) = acceptance else { continue };
        let group = work.groups.entry(key).or_default();
        if legacy_end.is_none() {
            group.weights.insert(id.clone(), ticket.frozen_weight);
        }
        // A container can carry the original estimate after a split. Its
        // children, not a second landing on the container, prove delivery.
        if row.get::<_, bool>(5)? {
            continue;
        }
        let member = group.members.entry(id).or_default();
        if track_pending
            && !revoked
            && legacy_end.is_none()
            && !commits.is_empty()
            && landing.is_none()
            && proofs.len() != commits.len()
        {
            member.pending_since = optional_time(row, 6)?;
        }
        if proofs.iter().any(|proof| proof.waived) {
            continue;
        }
        if revoked && legacy_end.is_none() {
            // The history row below supplies the end of this interval.
            continue;
        }
        let Some(at) = proofs.iter().map(|p| p.at).max() else {
            continue;
        };
        let until = legacy_end
            .into_iter()
            .chain(landing.and_then(|l| l.first_withdrawal))
            .min();
        if at > now || until.is_some_and(|end| at >= end) || commits.len() != proofs.len() {
            continue;
        }
        member.intervals.push((at, until));
        member.current |= !revoked && until.is_none() && ticket.status == "closed";
        member.commits.extend(commits);
        group.product |= proofs.iter().any(|p| p.product == Some(true));
    }
    train.apply(&mut work, &promotions, &by_id, start);
    Ok(work)
}

fn qualifies(tickets: &Tickets, ticket: &Ticket) -> bool {
    !matches!(
        tickets.class.get(&ticket.id),
        Some(&("repair" | "round" | "fault"))
    ) && !ticket.labels.iter().any(|label| {
        matches!(
            label.as_str(),
            "upkeep"
                | "test-only"
                | "cache-audit"
                | "documentation"
                | "docs"
                | "repair"
                | "infrastructure"
                | "infra"
                | "research"
                | "maintenance"
                | "tooling"
        )
    })
}

/// The denominator is the cohort whose full seven days ended in this window.
/// A revert must not remove a defective acceptance from that denominator.
fn summary(
    conn: &Connection,
    period: &Period,
    tickets: &Tickets,
    spend: &Spend,
) -> StoreResult<Lines> {
    let now = time(&period.now)?;
    let start = conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%fZ',?1,?2)",
        params![period.now, period.since],
        |row| time(&row.get::<_, String>(0)?),
    )?;
    let staffed = staffed(conn, period, start, now)?;
    let policy = candidate_round::policy(conn)?;
    let train_report = train_store::report(conn, policy.as_ref(), now)?;
    let history = if train_report.is_some() {
        train::History::read(conn, now)?
    } else {
        train::History::default()
    };
    let work = collect(conn, tickets, start, now, &history, train_report.is_some())?;
    let mut reports = BTreeMap::<String, Vec<_>>::new();
    let mut stmt = conn.prepare(ESCAPES)?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        reports
            .entry(row.get(0)?)
            .or_default()
            .push((time(&row.get::<_, String>(1)?)?, row.get::<_, String>(2)?));
    }
    let (mut accepted, mut minutes, mut mature, mut escaped) = (0_u64, 0_u64, 0_u64, 0_u64);
    let mut sources = BTreeMap::<&str, u64>::new();
    for group in work.groups.values() {
        if !group.product {
            continue;
        }
        let Some(first) = group.first_complete() else {
            continue;
        };
        if first >= start && group.members.values().all(|member| member.current) {
            accepted += 1;
            minutes += group.weights.values().copied().map(u64::from).sum::<u64>();
        }
        let through = first.plus_seconds(WEEK);
        if through < start || through > now {
            continue;
        }
        mature += 1;
        let defects: BTreeSet<_> = group
            .members
            .values()
            .flat_map(|m| &m.commits)
            .filter_map(|commit| reports.get(commit))
            .flatten()
            .filter(|(at, _)| *at >= first && *at < through)
            .map(|(_, source)| source.as_str())
            .collect();
        if !defects.is_empty() {
            escaped += 1;
        }
        for source in defects {
            *sources.entry(source).or_default() += 1;
        }
    }
    let rate = |count: u64| (staffed > 0.0).then_some(count as f64 / staffed);
    let per_100 = (mature > 0).then_some(100.0 * escaped as f64 / mature as f64);
    let show = |n: Option<f64>| n.map_or_else(|| "n/a".to_owned(), |x| format!("{x:.2}"));
    let raw = work.raw.len() as u64;
    let waived = work.waived.len();
    let cost = spend.dollars.values().sum::<f64>();
    let lines = vec![
        format!(
            "{accepted} product acceptances in {staffed:.2} staffed fleet hours ({} per hour). Total spend including maintenance was ${cost:.2}.",
            show(rate(accepted))
        ),
        format!(
            "{raw} product commits ({} per hour), {minutes} frozen estimate minutes ({} per hour). {} landings lack complete evidence. Excluded {waived} waived product commits.",
            show(rate(raw)),
            show(rate(minutes)),
            work.unknown
        ),
        format!(
            "{escaped} of {mature} acceptances had a reported escape in their first seven days ({} per 100).",
            show(per_100)
        ),
    ];
    let data = json!({
        "staffed_hours":staffed, "accepted":accepted,"accepted_per_hour":rate(accepted),
        "waived_product_commits":waived, "product_commits":raw,"product_commits_per_hour":rate(raw),
        "frozen_minutes":minutes,"frozen_minutes_per_hour":rate(minutes),
        "unproven_landings":work.unknown,"total_dollars":cost,
        "cohort_7d":{"mature":mature,"escaped":escaped,"per_100":per_100,"sources":sources}
    });
    let mut report = (lines, data);
    if let Some(train) = train_report {
        append_train(&mut report, &work, &train, now);
    }
    Ok(report)
}

fn append_train((lines, data): &mut Lines, work: &Work, train: &Report, now: Timestamp) {
    let pending_since = work.groups.values().filter_map(|group| {
        group
            .members
            .values()
            .filter(|m| !m.current)
            .filter_map(|m| m.pending_since)
            .min()
    });
    let (pending, oldest_pending) = pending_since.fold((0, None), |(count, oldest), at| {
        (
            count + 1,
            Some(oldest.map_or(at, |old: Timestamp| old.min(at))),
        )
    });
    let age = oldest_pending.map(|since| now.seconds_since(since).max(0.0) / 3600.0);
    let age_text = age.map_or_else(String::new, |age| {
        format!(" The oldest has waited {age:.2} h.")
    });
    lines.push(format!(
        "Pending delivery for {pending} product acceptance{}.{age_text}",
        if pending == 1 { "" } else { "s" }
    ));
    lines.extend(train.lines());
    data["pending_acceptances"] = json!(pending);
    data["oldest_pending_at"] = json!(oldest_pending);
    data["oldest_pending_hours"] = json!(age);
    data["train"] = json!(train);
}

pub(super) fn report(
    conn: &Connection,
    period: &Period,
    tickets: &Tickets,
    spend: &Spend,
) -> Result<Lines, String> {
    summary(conn, period, tickets, spend).map_err(|error| error.to_string())
}

fn promotion_rows(conn: &Connection) -> rusqlite::Result<BTreeMap<String, Promotion>> {
    let mut promotions = BTreeMap::new();
    let mut stmt = conn.prepare(if conn.table_exists(None, "waived_promotions")? {
        PROMOTIONS
    } else {
        LEGACY_PROMOTIONS
    })?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        promotions.insert(
            row.get::<_, String>(0)?,
            Promotion {
                at: time(&row.get::<_, String>(1)?)?,
                product: row.get(2)?,
                waived: row.get::<_, Option<String>>(3)?.is_some(),
                prefix: row.get(4)?,
            },
        );
    }
    Ok(promotions)
}
