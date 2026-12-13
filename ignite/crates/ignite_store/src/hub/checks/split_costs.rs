//! A split Nextest run used to attach every result to its first command.
//! A binary absent from that command looks unmeasured. Reconstruct only
//! local commands with matching run units and impossible repeated charges.

use super::{Cursor, Prices, RECENT, scale};
use crate::hub::meta;
use crate::{Result, StoreError};
use ignite_core::score;
use rusqlite::{Connection, TransactionBehavior, params};
use std::collections::{BTreeMap, BTreeSet};

const KEY: &str = "local_test_prices_split_v2";
const ROWS: i64 = 2048;
const OLDER_KEY: &str = "local_test_prices_split_v3";
const HISTORY: i64 = 4 * RECENT;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Window {
    Recent,
    Older,
}
impl Window {
    fn key(self) -> &'static str {
        match self {
            Self::Recent => KEY,
            Self::Older => OLDER_KEY,
        }
    }
}
const PARTS: i64 = 64;
const RECORD_GAP: i64 = 2048;

struct Row {
    prices: Prices,
    raw: String,
    // The daily baseline belongs to the previous day. Replace it only
    // when it too was a copy of a command that ran before that day.
    baseline: Option<(i64, f64, f64)>,
}

pub(super) fn repair(conn: &mut Connection) -> Result<()> {
    // Complete one bounded page per upkeep pass. A fresh hub first
    // finishes the recent window, then advances only over earlier batches.
    // A hub that already finished keeps the same boundary across upgrades.
    let (mut cursor, window) = match meta::get::<Cursor>(conn, KEY)? {
        Some(recent) if recent.families.is_empty() => {
            let older = match meta::get::<Cursor>(conn, OLDER_KEY)? {
                Some(saved) if saved.families.is_empty() => return Ok(()),
                Some(saved) => saved,
                None if recent.through <= RECENT => return Ok(()),
                None => Cursor::between(
                    conn,
                    recent.through,
                    recent.through - HISTORY,
                    recent.through - RECENT,
                )?,
            };
            (older, Window::Older)
        }
        Some(saved) => (saved, Window::Recent),
        None => (Cursor::start(conn)?, Window::Recent),
    };
    let mut rows = Vec::new();
    if let Some(family) = cursor.families.last() {
        let mut stmt = conn.prepare(
            "SELECT check_name,costs,unit FROM check_costs
             WHERE check_name>max(?1||':',?2) AND check_name<?1||';'
             ORDER BY check_name LIMIT ?3",
        )?;
        let mut page = stmt.query(params![family, cursor.after, ROWS])?;
        let mut count = 0;
        while let Some(row) = page.next()? {
            count += 1;
            cursor.after = row.get(0)?;
            let raw: String = row.get(1)?;
            let unit: String = row.get(2)?;
            let costs: Vec<f64> = serde_json::from_str(&raw)
                .map_err(|e| StoreError::Invalid(format!("stored costs: {e}")))?;
            if costs
                .iter()
                .any(|v| *v >= score::OFF_HOST_MIN_WALL_S * scale(&unit))
            {
                rows.push(Row {
                    prices: Prices {
                        name: cursor.after.clone(),
                        costs,
                        unit,
                    },
                    raw,
                    baseline: None,
                });
            }
        }
        correct(conn, family, cursor.through, window, &mut rows)?;
        if count < ROWS {
            cursor.families.pop();
            cursor.after.clear();
        }
    }

    // History scans and grouping never occupy the writer. A result that
    // arrived meanwhile wins over the snapshot used to derive this price.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    {
        let mut update=tx.prepare(
            "UPDATE check_costs SET costs=?2,median=?3,
               day_median=CASE WHEN ?9 AND day>?4 AND day_unit=unit AND day_median=?5 THEN ?6 ELSE day_median END
             WHERE check_name=?1 AND unit=?7 AND costs=?8")?;
        for row in rows {
            let Some((day, old, new)) = row.baseline else {
                continue;
            };
            let p = row.prices;
            let raw = serde_json::to_string(&p.costs).expect("finite costs");
            update.execute(params![
                p.name,
                raw,
                crate::hub::checks::median(&p.costs),
                day,
                old,
                new,
                p.unit,
                row.raw,
                window == Window::Recent
            ])?;
        }
    }
    meta::put(&tx, window.key(), &cursor)?;
    tx.commit()?;
    Ok(())
}

#[derive(Default)]
struct Copies {
    // A price that matches more than one command cannot establish its origin.
    anchors: BTreeSet<i64>,
    members: BTreeSet<usize>,
}

fn correct(
    conn: &Connection,
    family: &str,
    through: i64,
    window: Window,
    rows: &mut [Row],
) -> Result<()> {
    let mut groups = BTreeMap::<(bool, u64), Copies>::new();
    for (index, row) in rows.iter().enumerate() {
        let p = &row.prices;
        for &v in &p.costs {
            if v >= score::OFF_HOST_MIN_WALL_S * scale(&p.unit) {
                groups
                    .entry((p.unit == "cpu_s", v.to_bits()))
                    .or_default()
                    .members
                    .insert(index);
            }
        }
    }
    groups.retain(|_, v| v.members.len() > 1);
    if groups.is_empty() {
        return Ok(());
    }
    // A clock in either window can make an older match ambiguous.
    anchors(conn, family, through - HISTORY, through, &mut groups)?;
    for ((cpu, bits), group) in groups {
        if group.anchors.len() != 1 {
            continue;
        }
        let id = *group.anchors.first().expect("one anchor");
        if (window == Window::Older) != (id <= through - RECENT) {
            continue;
        }
        let parts = commands(conn, id, through)?;
        if parts.is_empty() {
            continue;
        }
        let copied = f64::from_bits(bits);
        let unit = if cpu { "cpu_s" } else { "instructions" };
        let mut members = Vec::new();
        let mut work = BTreeSet::new();
        let mut proof = conn.prepare_cached(
            "SELECT EXISTS(SELECT 1 FROM results r JOIN records c ON c.id=r.record AND c.machine=r.machine
             WHERE r.check_name=?1 AND r.record=?2)")?;
        for i in group.members {
            let name = &rows[i].prices.name;
            let matching: Vec<_> = parts
                .iter()
                .enumerate()
                .filter(|(_, p)| p.binaries.iter().any(|f| name.starts_with(f)))
                .map(|(j, _)| j)
                .collect();
            if matching.is_empty() {
                continue;
            }
            let direct = window == Window::Recent
                && proof.query_row(params![name, id], |r| r.get::<_, bool>(0))?;
            // A rounded duration alone could just be a common price. For
            // an overwritten key require the precise command clock and a
            // second copy, never a rounded number or the command CPU.
            let clock = parts[0].wall * scale(unit);
            let precise = clock_bits(clock).contains(&copied.to_bits())
                && (parts[0].wall * 1e6).fract().abs() > 1e-6;
            if !(direct || precise) {
                continue;
            }
            members.push(i);
            work.extend(matching);
        }
        let total: f64 = work
            .iter()
            .map(|&i| {
                let p = &parts[i];
                let scaled = p.cpu * scale(unit);
                if cpu {
                    scaled
                } else {
                    scaled.max(p.instructions)
                }
            })
            .sum();
        let n = f64::from(u32::try_from(members.len()).expect("one bounded page"));
        if n < 2. || total <= 0. || total >= n * copied {
            continue;
        }
        let shared = total / n;
        for i in members {
            let row = &mut rows[i];
            if let Some(v) = row.prices.costs.iter_mut().find(|v| v.to_bits() == bits) {
                *v = shared;
                row.baseline = Some((parts[0].day, copied, shared));
            }
        }
    }
    Ok(())
}

// A check cost is a JSON number. Its shortest spelling can decode to a
// different bit pattern when the next sample is appended. Accept only
// the original value or the result of the cost writer and reader.
fn clock_bits(clock: f64) -> [u64; 2] {
    let raw = serde_json::to_string(&clock).expect("number");
    let stored: f64 = serde_json::from_str(&raw).unwrap_or(clock);
    [clock.to_bits(), stored.to_bits()]
}

fn anchors(
    conn: &Connection,
    family: &str,
    after: i64,
    through: i64,
    groups: &mut BTreeMap<(bool, u64), Copies>,
) -> Result<()> {
    // Scan recent record IDs once per page, independently of the result
    // hashes. A later execution may have replaced the only cached key.
    let mut stmt = conn.prepare(
        "SELECT id,cpu_s,wall_s,instructions FROM records
         WHERE id>?1 AND id<=?2 AND family=?3 AND wall_s>=?4",
    )?;
    let mut history = stmt.query(params![after, through, family, score::OFF_HOST_MIN_WALL_S])?;
    while let Some(row) = history.next()? {
        let id: i64 = row.get(0)?;
        let cpu: f64 = row.get(1)?;
        let wall: f64 = row.get(2)?;
        let instructions = row.get::<_, Option<f64>>(3)?.unwrap_or(0.) / 1e9;
        for key in [
            (true, cpu),
            (true, wall),
            (false, instructions),
            (false, wall * scale("instructions")),
        ] {
            for bits in clock_bits(key.1) {
                if let Some(group) = groups.get_mut(&(key.0, bits)) {
                    group.anchors.insert(id);
                }
            }
        }
    }
    Ok(())
}

struct Command {
    cpu: f64,
    wall: f64,
    instructions: f64,
    day: i64,
    binaries: Vec<String>,
}

fn commands(conn: &Connection, id: i64, through: i64) -> Result<Vec<Command>> {
    let mut stmt = conn.prepare_cached(
        "SELECT r.id,r.cpu_s,r.wall_s,r.instructions,unixepoch(r.at)/86400,
            julianday(r.at)*86400,r.queued_s,r.outcome,r.family
         FROM records a JOIN records r ON r.id>=a.id AND r.id<=?2
            AND r.family=a.family AND r.machine=a.machine AND r.tree IS a.tree
            AND r.class=a.class AND r.verb=a.verb AND r.ignite=a.ignite
            AND r.ticket IS a.ticket AND r.session IS a.session
            AND r.operation_id IS a.operation_id AND r.commit_sha IS a.commit_sha
         WHERE a.id=?1 AND a.tree IS NOT NULL
            AND (a.session IS NOT NULL OR a.operation_id IS NOT NULL OR a.commit_sha IS NOT NULL)
         ORDER BY r.id LIMIT ?3",
    )?;
    let mut records = stmt.query(params![id, through.min(id + RECORD_GAP), PARTS])?;
    let mut units = conn.prepare_cached(
        "SELECT ?2||':'||crate_name||'::' FROM compile_units
         WHERE record=?1 AND mode='run' AND (cpu_s>0 OR instructions>0)",
    )?;
    let mut parts = Vec::new();
    let mut previous = None;
    let mut complete = false;
    while let Some(row) = records.next()? {
        let number: i64 = row.get(0)?;
        let cpu: f64 = row.get(1)?;
        let wall: f64 = row.get(2)?;
        let end: f64 = row.get(5)?;
        let queued: f64 = row.get(6)?;
        let outcome: Option<String> = row.get(7)?;
        let family: String = row.get(8)?;
        if cpu <= 0. || wall <= 0. || score::is_off_host(cpu, wall, 1) {
            break;
        }
        // The daemon executes parts serially. Allow for collecting test
        // output, reporting the record and waiting for the next permit.
        if let Some(at) = previous
            && !(-2.0..=30.).contains(&(end - wall - queued - at))
        {
            break;
        }
        let binaries = units
            .query_map(params![number, family], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if binaries.is_empty() {
            break;
        }
        complete = matches!(outcome.as_deref(), Some("pass" | "fail"));
        if outcome.is_some() && !complete {
            break;
        }
        previous = Some(end);
        parts.push(Command {
            cpu,
            wall,
            instructions: row.get::<_, Option<f64>>(3)?.unwrap_or(0.) / 1e9,
            day: row.get(4)?,
            binaries,
        });
    }
    // Older gates did not distinguish a failed command from cancellation.
    // A subsequent part proves the previous one did not stop the split.
    if !complete {
        parts.pop();
    }
    Ok(parts)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::{
        self,
        checks::{add_cost, repair_batch_costs},
    };

    const WALL: f64 = 588.574_766_766;
    const CPU: f64 = 11.827_604;

    fn fixture() -> Connection {
        let db = hub::open_in_memory().unwrap();
        db.execute_batch("INSERT INTO records
          (id,machine,tree,session,verb,class,family,queued_s,wall_s,cpu_s,peak_mb,ignite,outcome,at) VALUES
          (1,'m','t','s','check','agent','suite',0,588.574766766,934.873744,0,'abcdef',NULL,'2026-12-12T00:00:00Z'),
          (301,'m','t','s','check','agent','suite',61,5.984572695,11.827604,0,'abcdef','pass','2026-12-12T00:01:17Z');
          INSERT INTO compile_units(record,crate_name,mode,cpu_s,rebuilt) VALUES
           (1,'first','run',0.2,0),(301,'pkg::all','run',0.1,0);").unwrap();
        meta::put(
            &db,
            super::super::CURSOR,
            &Cursor {
                through: 1,
                families: Vec::new(),
                after: String::new(),
            },
        )
        .unwrap();
        db
    }

    fn price(db: &Connection, i: i64, value: f64) {
        let check = format!("suite:pkg::all::test_{i}");
        db.execute(
            "INSERT INTO results(check_name,hash,outcome,machine,record,at,last_lookup)
          VALUES(?1,'z','pass','m',1,'2026-12-12T00:01:19Z','2026-12-12T00:01:19Z')",
            [&check],
        )
        .unwrap();
        add_cost(db, &check, value, "cpu_s", 20799).unwrap();
    }
    fn median(db: &Connection, i: i64) -> f64 {
        db.query_row(
            "SELECT median FROM check_costs WHERE check_name=?1",
            [format!("suite:pkg::all::test_{i}")],
            |r| r.get(0),
        )
        .unwrap()
    }
    #[test]
    fn split_costs_use_only_the_part_that_ran_the_binary_even_after_the_original_cursor_finished() {
        let mut db = fixture();
        db.execute_batch(
            "WITH RECURSIVE seq(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM seq WHERE i<2048)
          INSERT INTO check_costs(check_name,unit) SELECT 'suite:abc::'||i,'cpu_s' FROM seq;",
        )
        .unwrap();
        for i in 0..45 {
            price(&db, i, WALL);
        }
        price(&db, 45, 490.123);
        // A later run can replace even the last retained result hash.
        db.execute(
            "DELETE FROM results WHERE check_name='suite:pkg::all::test_0'",
            [],
        )
        .unwrap();
        repair_batch_costs(&mut db).unwrap();
        assert_eq!(median(&db, 0).to_bits(), WALL.to_bits());
        for _ in 0..3 {
            repair_batch_costs(&mut db).unwrap();
        }
        for i in 0..45 {
            assert!((median(&db, i) - CPU / 45.).abs() < 1e-9);
        }
        assert_eq!(median(&db, 45).to_bits(), 490.123_f64.to_bits());
        let raw: i64 = db
            .query_row(
                "SELECT count(*) FROM results WHERE record=1 AND outcome='pass'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(raw, 45);
    }

    #[test]
    fn split_costs_require_a_local_measured_sibling_and_the_same_execution() {
        for change in [
            "UPDATE records SET machine='other' WHERE id=301",
            "UPDATE records SET operation_id='later' WHERE id=301",
            "UPDATE records SET session='other' WHERE id=301",
            "UPDATE records SET at='2026-12-12T10:30:00Z' WHERE id=301",
            "UPDATE records SET outcome=NULL WHERE id=301",
            "UPDATE records SET cpu_s=0.1 WHERE id=301",
            "UPDATE records SET cpu_s=0.1 WHERE id=1",
            "UPDATE compile_units SET mode='build' WHERE record=301",
            "UPDATE compile_units SET crate_name='pkg::all_other' WHERE record=301",
            "UPDATE compile_units SET cpu_s=0 WHERE record=301",
            "UPDATE records SET wall_s=588.574766766 WHERE id=301",
        ] {
            let mut db = fixture();
            db.execute_batch(change).unwrap();
            for i in 0..7 {
                price(&db, i, WALL);
            }
            repair_batch_costs(&mut db).unwrap();
            assert_eq!(median(&db, 0).to_bits(), WALL.to_bits(), "{change}");
        }
    }

    #[test]
    fn a_rounded_split_charge_needs_the_actual_record_regardless_of_hash_order() {
        let mut db = fixture();
        db.execute("UPDATE records SET wall_s=588 WHERE id=1", [])
            .unwrap();
        for i in 0..3 {
            price(&db, i, 588.);
        }
        db.execute_batch("DELETE FROM results WHERE check_name='suite:pkg::all::test_2';
          WITH RECURSIVE seq(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM seq WHERE i<45)
          INSERT INTO results(check_name,hash,outcome,machine,record,at,last_lookup)
          SELECT check_name,'a'||i,'pass','m',0,'2026-12-10T00:00:00Z','' FROM results CROSS JOIN seq;").unwrap();
        repair_batch_costs(&mut db).unwrap();
        assert!((median(&db, 0) - CPU / 2.).abs() < 1e-9);
        assert!((median(&db, 1) - CPU / 2.).abs() < 1e-9);
        assert_eq!(median(&db, 2).to_bits(), 588_f64.to_bits());
    }

    #[test]
    fn a_second_binary_in_an_instruction_batch_keeps_at_least_its_full_measured_work() {
        let mut db = fixture();
        let measured = CPU * scale("instructions") + 10.;
        db.execute(
            "UPDATE records SET instructions=?1 WHERE id=301",
            [measured * 1e9],
        )
        .unwrap();
        for i in 0..12 {
            price(&db, i, WALL * scale("instructions"));
        }
        db.execute("UPDATE check_costs SET unit='instructions'", [])
            .unwrap();
        repair_batch_costs(&mut db).unwrap();
        assert!((median(&db, 0) * 12. - measured).abs() < 1e-8);
    }

    const FIRST: f64 = 620.330_462_084;
    const SECOND: f64 = 547.584_811_666;
    const SECOND_CPU: f64 = 692.715_515_708_333_3;
    const THROUGH: i64 = 100_001;
    fn archived(completed: bool) -> Connection {
        let db = fixture();
        db.execute_batch("INSERT INTO records(id,machine,tree,session,verb,class,family,queued_s,wall_s,cpu_s,peak_mb,ignite,outcome,at) VALUES
        (1501,'m','t','other','check','agent','suite',0,547.584811666,692.7155157083333,0,'abcdef','pass','2026-12-12T01:00:00Z'),
        (100001,'m','t','later','check','agent','suite',0,1,1,0,'abcdef','pass','2026-12-12T02:00:00Z');
        INSERT INTO compile_units(record,crate_name,mode,cpu_s,rebuilt) VALUES (1501,'pkg::all','run',1,0);").unwrap();
        db.execute("UPDATE records SET wall_s=?1 WHERE id=1", [FIRST])
            .unwrap();
        if completed {
            meta::put(
                &db,
                KEY,
                &Cursor {
                    through: THROUGH,
                    families: vec![],
                    after: String::new(),
                },
            )
            .unwrap();
        }
        db
    }

    #[test]
    fn older_clocks_share_only_the_missing_work_and_do_not_rewrite_history() {
        for completed in [false, true] {
            let mut db = archived(completed);
            let scale = scale("instructions");
            // Two groups share the first clock. Only one retained the
            // second whole-command clock. The other was already repriced.
            for i in 0..153 {
                price(&db, i, FIRST * scale);
                let check = format!("suite:pkg::all::test_{i}");
                let other = if i < 29 { SECOND } else { SECOND_CPU / 146. };
                add_cost(&db, &check, other * scale, "cpu_s", 20800).unwrap();
            }
            db.execute(
                "UPDATE check_costs SET unit='instructions',day_unit='instructions'",
                [],
            )
            .unwrap();
            for _ in 0..3 {
                repair_batch_costs(&mut db).unwrap();
            }
            let old = meta::get::<Cursor>(&db, KEY).unwrap().unwrap();
            assert_eq!(old.through, THROUGH);
            assert!(old.families.is_empty());
            let corrected = meta::get::<Cursor>(&db, OLDER_KEY).unwrap().unwrap();
            assert_eq!(corrected.through, THROUGH);
            assert!(corrected.families.is_empty());
            let mut first = 0.;
            let mut second = 0.;
            for i in 0..153 {
                let check = format!("suite:pkg::all::test_{i}");
                let (raw, baseline): (String, f64) = db
                    .query_row(
                        "SELECT costs,day_median FROM check_costs WHERE check_name=?1",
                        [check],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .unwrap();
                let values: Vec<f64> = serde_json::from_str(&raw).unwrap();
                first += values[0] / scale;
                if i < 29 {
                    second += values[1] / scale;
                } else {
                    assert!((values[1] / scale - SECOND_CPU / 146.).abs() < 1e-8);
                }
                assert!((baseline / scale - FIRST).abs() < 1e-8);
                assert!((median(&db, i) - f64::midpoint(values[0], values[1])).abs() < 1e-8);
            }
            assert!((first - CPU).abs() < 1e-8);
            assert!((second - SECOND_CPU).abs() < 1e-8);
            assert_eq!(
                db.query_row(
                    "SELECT count(*) FROM results WHERE outcome='pass' AND record=1",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
                153
            );
            let saved = median(&db, 2);
            repair_batch_costs(&mut db).unwrap();
            assert_eq!(median(&db, 2).to_bits(), saved.to_bits());
        }
    }

    #[test]
    fn a_neighbor_beyond_the_stored_clock_has_no_evidence() {
        let mut db = archived(true);
        let clock = FIRST * scale("instructions");
        let near = clock.next_up();
        assert!(!clock_bits(clock).contains(&clock_bits(near)[1]));
        for i in 0..3 {
            price(&db, i, near);
        }
        db.execute("UPDATE check_costs SET unit='instructions'", [])
            .unwrap();
        repair_batch_costs(&mut db).unwrap();
        assert_eq!(median(&db, 2).to_bits(), near.to_bits());
    }

    #[test]
    fn older_batches_reject_unmeasured_ambiguous_and_off_host_clocks() {
        for sql in [
            "UPDATE records SET cpu_s=0.1 WHERE id=1",
            "UPDATE records SET cpu_s=0.1 WHERE id=301",
            "UPDATE compile_units SET cpu_s=0 WHERE record=301",
            "UPDATE records SET wall_s=620.330462084 WHERE id=1501",
            "UPDATE records SET wall_s=620.330462084 WHERE id=100001",
            "UPDATE records SET operation_id='different' WHERE id=301",
        ] {
            let mut db = archived(true);
            for i in 0..3 {
                price(&db, i, FIRST);
            }
            db.execute_batch(sql).unwrap();
            repair_batch_costs(&mut db).unwrap();
            assert_eq!(median(&db, 2).to_bits(), FIRST.to_bits(), "{sql}");
        }
    }
}
