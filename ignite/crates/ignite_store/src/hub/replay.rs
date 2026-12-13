//! Defect replay on an immutable snapshot. Neither today's aggregate scores nor
//! the repair itself can establish which checks could have detected a failure.
//! Only the small projection for confirmed product repairs leaves the hub.

use super::{fix_outcomes, results::parse};
use crate::Result;
use ignite_core::time::Timestamp;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_ROWS: usize = 512;
const MAX_WINDOWS: usize = 32;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Projection {
    pub truncated: bool,
    pub rows: Vec<Observation>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub episode: String,
    pub check: String,
    pub control: Option<Control>,
    pub severe: bool,
    pub failed: Option<Timestamp>,
    pub prior: Option<Prior>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Control {
    Gate,
    Candidate,
    Nightly,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Prior {
    pub gate: bool,
    pub candidate: bool,
    pub through_seconds: Option<f64>,
}

struct Fix {
    ticket: String,
    seq: i64,
    check: String,
    source: String,
    bad: Option<String>,
    closed: String,
    severe: bool,
    previous: Option<String>,
    opened: Option<String>,
}

/// A gate observation is tied to a ticket and a regression to its exact first
/// bad commit. A newer cached pass, a later failure after a reopening, or an
/// unrelated failure of the same name supplies no evidence for this repair.
fn failure(conn: &Connection, fix: &Fix) -> Result<Option<Timestamp>> {
    let failed: Option<String> = conn
        .prepare_cached(
            "SELECT min(r.at) FROM results r JOIN records c
            ON c.id=r.record AND c.machine=r.machine
          WHERE r.check_name=?1 AND r.outcome='fail'
          AND r.at<?2 AND c.at<?2 AND r.at>coalesce(?3,'') AND c.at>coalesce(?3,'')
          AND ((?4='gate' AND c.ticket=?5 AND c.class='land') OR
               (?4='regression' AND c.commit_sha=?6 AND c.class='tip'))",
        )?
        .query_row(
            params![
                fix.check,
                fix.closed,
                fix.previous,
                fix.source,
                fix.ticket,
                fix.bad
            ],
            |r| r.get(0),
        )?;
    failed
        .as_deref()
        .map(|s| parse("failure time", s))
        .transpose()
}

fn control(conn: &Connection, fix: &Fix, failed: Option<Timestamp>) -> Result<Option<Control>> {
    if fix.source == "gate" {
        return Ok(Some(Control::Gate));
    }
    let Some(at) = failed else { return Ok(None) };
    let promoted: Option<String> = if conn.table_exists(None, "promoted_commits")? {
        conn.prepare_cached("SELECT min(promoted_at) FROM promoted_commits WHERE commit_sha=?1")?
            .query_row([&fix.bad], |r| r.get(0))?
    } else {
        None
    };
    if let Some(time) = promoted {
        return Ok(Some(if at < parse("promotion time", &time)? {
            Control::Candidate
        } else {
            Control::Nightly
        }));
    }
    // A withheld commit might never be promoted. Mixed stages within a
    // day cannot establish which stage produced this particular result.
    if !conn.table_exists(None, "check_run_days")? {
        return Ok(None);
    }
    let (before, after): (bool, bool) = conn
        .prepare_cached(
            "SELECT coalesce(max(stage='tipbefore'),0),coalesce(max(stage='tipafter'),0)
         FROM check_run_days WHERE day=?1 AND check_name=?2 AND failures>0",
        )?
        .query_row(params![at.day(), fix.check], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(match (before, after) {
        (true, false) => Some(Control::Candidate),
        (false, true) => Some(Control::Nightly),
        _ => None,
    })
}

type Window = BTreeMap<String, Prior>;

/// A check may have many stages and days. Aggregate its runs with the
/// `check_name`, `day` index, then stream the entire family in value order.
/// Retain only the prefixes needed to judge the observed defects. Dropping
/// even one earlier check would make the remaining budget look larger.
fn window(
    conn: &Connection,
    family: &str,
    at: Timestamp,
    needed: &BTreeSet<&str>,
) -> Result<Window> {
    let from = format!("{family}:");
    let to = format!("{family};");
    let day = at.day();
    let since = at.plus_seconds(-30. * 86400.).day();
    // This is score::shares::value with the same listing estimate as the
    // live selector. Use only whole days strictly before the first failure.
    // Missing CPU history makes the rank unknown even for a measured peer.
    let mut runs = conn.prepare_cached(&format!(
        "WITH sample AS MATERIALIZED (
            SELECT check_name,max(stage='gate') AS gate,max(stage='tipbefore') AS candidate,
                   sum(cpu_s)/sum(runs) AS seconds,sum(runs) AS n,sum(failures) AS failed
            FROM check_run_days
            WHERE check_name>=?1 AND check_name<?2 AND day>=?3 AND day<?4 AND runs>0
            GROUP BY check_name
         ), stats AS (
            SELECT min(seconds)/count(*) AS overhead,
                   1.0*sum(failed)/sum(n) AS rate FROM sample
         ), catches AS (
            SELECT check_name,count(*) AS products FROM {}
            WHERE check_name>=?1 AND check_name<?2 AND at>=?3 AND at<?4 AND outcome='product'
            GROUP BY check_name
         )
         SELECT s.check_name,s.gate,s.candidate,s.seconds+t.overhead,t.overhead>0
         FROM sample s CROSS JOIN stats t LEFT JOIN catches c USING(check_name)
         ORDER BY (coalesce(c.products,0)+20.0*t.rate)/(s.seconds+t.overhead) DESC,
                  s.check_name",
        fix_outcomes::history(conn)?
    ))?;
    let mut rows = runs.query(params![from, to, since, day])?;
    let mut samples = Window::new();
    let mut sum = 0.;
    while let Some(row) = rows.next()? {
        sum += row.get::<_, f64>(3)?;
        let name = row
            .get_ref(0)?
            .as_str()
            .map_err(|e| crate::StoreError::Invalid(e.to_string()))?;
        if needed.contains(name) {
            samples.insert(
                name.to_owned(),
                Prior {
                    gate: row.get(1)?,
                    candidate: row.get(2)?,
                    through_seconds: (row.get::<_, bool>(4)? && sum.is_finite()).then_some(sum),
                },
            );
            if samples.len() == needed.len() {
                break;
            }
        }
    }
    Ok(samples)
}

pub fn project(conn: &Connection, since: Timestamp, now: Timestamp) -> Result<Projection> {
    // A deferred read sees the same history for the defect list and all its
    // windows. The hub can keep committing new results on its WAL writer.
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Deferred)?;
    let projection = snapshot(&tx, since, now)?;
    tx.commit()?;
    Ok(projection)
}

fn snapshot(conn: &Connection, since: Timestamp, now: Timestamp) -> Result<Projection> {
    let history = fix_outcomes::history(conn)?;
    let mut stmt = conn.prepare(&format!(
        "SELECT h.ticket,h.close_seq,h.check_name,h.source,h.first_bad,h.at,
            EXISTS(SELECT 1 FROM tickets t,json_each(t.labels) j
                WHERE t.id=h.ticket AND j.value IN ('severe','severity:severe')),
            (SELECT max(p.at) FROM {history} p
                WHERE p.ticket=h.ticket AND p.close_seq<h.close_seq),
            (SELECT t.created_at FROM tickets t WHERE t.id=h.ticket)
         FROM {history} h WHERE h.outcome='product' AND h.at>=?1 AND h.at<=?2
         ORDER BY h.at DESC,h.close_seq DESC,h.check_name LIMIT ?3"
    ))?;
    let rows = stmt.query_map(
        params![
            since.to_string(),
            now.to_string(),
            i64::try_from(MAX_ROWS + 1).unwrap()
        ],
        |r| {
            Ok(Fix {
                ticket: r.get(0)?,
                seq: r.get(1)?,
                check: r.get(2)?,
                source: r.get(3)?,
                bad: r.get(4)?,
                closed: r.get(5)?,
                severe: r.get(6)?,
                previous: r.get(7)?,
                opened: r.get(8)?,
            })
        },
    )?;
    let mut report = Projection::default();
    let mut first = BTreeMap::<String, Timestamp>::new();
    for item in rows {
        if report.rows.len() == MAX_ROWS {
            report.truncated = true;
            break;
        }
        let fix = item?;
        // The same culprit can have several reporting checks or tickets.
        // A reopened ticket may describe a later occurrence of the same bug.
        let episode = match &fix.bad {
            Some(bad) if fix.previous.is_none() => format!("commit-{bad}"),
            Some(bad) => format!("commit-{bad}-{}-{}", fix.ticket, fix.seq),
            _ => format!("{}-{}", fix.ticket, fix.seq),
        };
        let failed = failure(conn, &fix)?;
        if let Some(at) = failed {
            // A gate may fail several days into work on a ticket. Tests
            // first listed on that branch cannot become historical proof.
            let at = if fix.source == "gate" {
                let opened = fix.previous.as_ref().or(fix.opened.as_ref());
                if let Some(s) = opened {
                    at.min(parse("start of ticket episode", s)?)
                } else {
                    at
                }
            } else {
                at
            };
            first
                .entry(episode.clone())
                .and_modify(|old| *old = (*old).min(at))
                .or_insert(at);
        }
        report.rows.push(Observation {
            episode,
            control: control(conn, &fix, failed)?,
            check: fix.check,
            failed,
            severe: fix.severe,
            prior: None,
        });
    }
    ranks(conn, report, &first)
}

fn ranks(
    conn: &Connection,
    mut report: Projection,
    first: &BTreeMap<String, Timestamp>,
) -> Result<Projection> {
    if !conn.table_exists(None, "check_run_days")? {
        return Ok(report);
    }
    let mut windows = BTreeMap::new();
    for (index, row) in report.rows.iter().enumerate() {
        let Some(&at) = first.get(&row.episode) else {
            continue;
        };
        let Some((family, _)) = row.check.split_once(':') else {
            continue;
        };
        let key = (family.to_owned(), at.day());
        if windows.len() >= MAX_WINDOWS && !windows.contains_key(&key) {
            report.truncated = true;
            continue;
        }
        let (_, checks) = windows.entry(key).or_insert_with(|| (at, Vec::new()));
        checks.push(index);
    }
    for ((family, _), (at, indices)) in windows {
        let needed = indices
            .iter()
            .map(|&i| report.rows[i].check.as_str())
            .collect();
        let samples = window(conn, &family, at, &needed)?;
        for index in indices {
            let row = &mut report.rows[index];
            row.prior = samples.get(&row.check).copied();
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub;

    #[test]
    fn replay_prices_the_entire_recording_matrix_but_keeps_only_the_requested_prefixes() {
        let db = hub::open_in_memory().unwrap();
        db.execute_batch("WITH RECURSIVE cases(n) AS (
              VALUES(1) UNION ALL SELECT n+1 FROM cases WHERE n<10000)
            INSERT INTO check_run_days
              SELECT '2026-11-01',printf('matrix:%05d/you/375x647',n),'gate',2,0,2 FROM cases
              UNION ALL
              SELECT '2026-11-02',printf('matrix:%05d/you/375x647',n),'tipbefore',1,0,1 FROM cases;
            INSERT INTO gate_fix_outcomes(close_seq,check_name,ticket,at,outcome,source)
              VALUES(1,'matrix:09999/you/375x647','other','2026-11-01T01:00:00.000Z','product','gate');
            PRAGMA query_only=ON;").unwrap();
        let first = "matrix:09999/you/375x647";
        let last = "matrix:10000/you/375x647";
        let at = "2026-11-03T00:00:00.000Z".parse().unwrap();
        let entries = window(&db, "matrix", at, &BTreeSet::from([first, last])).unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries[last].gate && entries[last].candidate);
        assert!((entries[first].through_seconds.unwrap() - 1.0001).abs() < 1e-9);
        assert!((entries[last].through_seconds.unwrap() - 10001.).abs() < 1e-6);
    }

    #[test]
    fn replay_reads_only_prior_days_and_never_reuses_a_failure_after_a_reopening() {
        let db = hub::open_in_memory().unwrap();
        db.execute_batch("INSERT INTO gate_fix_outcomes(close_seq,check_name,ticket,at,outcome,source) VALUES
            (1,'a:slow','task','2026-11-03T00:00:00.000Z','product','gate'),
            (1,'a:new','task','2026-11-03T00:00:00.000Z','product','gate'),
            (2,'a:slow','task','2026-11-05T00:00:00.000Z','product','gate'),
            (3,'a:slow','next','2026-11-06T00:00:00.000Z','test-only','gate');
            INSERT INTO records(id,machine,ticket,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
            VALUES(1,'m','task','gate','land',0,1,1,1,'abcd','2026-11-02T00:00:00.000Z');
            INSERT INTO results(check_name,hash,outcome,machine,record,at,last_lookup) VALUES
            ('a:slow','a','fail','m',1,'2026-11-02T00:00:01.000Z',''),
            ('a:new','a','fail','m',1,'2026-11-02T00:00:01.000Z','');
            INSERT INTO check_run_days VALUES
            ('2026-11-01','a:slow','gate',1,0,1),
            ('2026-11-02','a:new','gate',1,1,20),
            ('2026-11-03','a:slow','gate',100,50,3000);
            PRAGMA query_only=ON;").unwrap();
        let history = project(
            &db,
            Timestamp::EPOCH,
            "2026-11-06T12:00:00.000Z".parse().unwrap(),
        )
        .unwrap();
        assert_eq!(history.rows.len(), 3);
        let old = &history.rows[2];
        assert_eq!(old.control, Some(Control::Gate));
        assert!((old.prior.unwrap().through_seconds.unwrap() - 2.).abs() < 1e-9);
        assert_eq!(old.episode, history.rows[1].episode);
        assert_ne!(old.episode, history.rows[0].episode);
        assert!(history.rows[1].prior.is_none());
        assert!(history.rows[0].failed.is_none());
    }

    #[test]
    fn replay_pairs_only_the_exact_culprit_and_does_not_use_a_later_ticket_as_proof() {
        let db = hub::open_in_memory().unwrap();
        db.execute_batch("INSERT INTO check_fix_outcomes
            (close_seq,check_name,ticket,at,outcome,source,first_bad) VALUES
            (1,'a:slow','one','2026-11-04T00:00:00.000Z','product','regression','bbbb'),
            (2,'a:fast','two','2026-11-05T00:00:00.000Z','product','regression','bbbb'),
            (3,'a:other','three','2026-11-06T00:00:00.000Z','product','regression','cccc');
            INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at)
            VALUES ('bbbb','cccc','2026-11-02T05:00:00.000Z');
            INSERT INTO records(id,machine,commit_sha,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
            VALUES(1,'m','bbbb','test','tip',0,1,1,1,'abcd','2026-11-02T00:00:00.000Z');
            INSERT INTO results(check_name,hash,outcome,machine,record,at,last_lookup) VALUES
            ('a:slow','a','fail','m',1,'2026-11-02T00:00:01.000Z',''),
            ('a:fast','a','fail','m',1,'2026-11-03T00:00:01.000Z',''),
            ('a:other','a','fail','m',1,'2026-11-03T00:00:01.000Z','');
            INSERT INTO check_run_days VALUES
            ('2026-11-01','a:slow','gate',1,0,1),
            ('2026-11-02','a:fast','tipbefore',1,0,1);
            PRAGMA query_only=ON;").unwrap();
        let history = project(
            &db,
            Timestamp::EPOCH,
            "2026-11-06T12:00:00.000Z".parse().unwrap(),
        )
        .unwrap();
        let [other, fast, slow] = history.rows.as_slice() else {
            panic!("expected three repairs")
        };
        assert_eq!(slow.episode, fast.episode);
        assert_eq!(slow.control, Some(Control::Candidate));
        assert_eq!(fast.control, Some(Control::Nightly));
        assert!(slow.prior.unwrap().gate);
        assert!(fast.prior.is_none());
        assert!(other.failed.is_none());
    }
}
