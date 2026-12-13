//! Older hubs priced some locally measured tests at the elapsed time of
//! their entire command. A fast test could then cost more than a whole gate.
//! Reprice only copies that still have their original batch evidence.

use ignite_core::score::{self, BILLIONS_PER_CPU_SECOND};
use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use crate::hub::meta;
use crate::{Result, StoreError};

#[path = "split_costs.rs"]
mod split;

const CURSOR: &str = "local_test_prices_v1";
const PAGE: i64 = 4096;
const RECENT: i64 = 65_536;

#[derive(Serialize, Deserialize)]
struct Cursor {
    through: i64,
    families: Vec<String>,
    after: String,
}

impl Cursor {
    fn start(conn: &Connection) -> Result<Self> {
        let through: i64 =
            conn.query_row("SELECT coalesce(max(id),0) FROM records", [], |r| r.get(0))?;
        Self::between(conn, through, through - RECENT, through)
    }

    // The older pass searches a disjoint range for candidate commands.
    // Keep the original upper bound to recognize later parts of a split.
    fn between(conn: &Connection, through: i64, after: i64, last: i64) -> Result<Self> {
        // Only test runners emit these units.
        let mut select = conn.prepare(
            "SELECT DISTINCT r.family FROM records r
             WHERE r.id > ?1 AND r.id <= ?3 AND r.family IS NOT NULL AND r.wall_s >= ?2
               AND EXISTS (SELECT 1 FROM compile_units u WHERE u.record=r.id AND u.mode='run')
             ORDER BY r.family",
        )?;
        let families = select
            .query_map(params![after, score::OFF_HOST_MIN_WALL_S, last], |row| {
                row.get(0)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Self {
            through,
            families,
            after: String::new(),
        })
    }
}

struct Prices {
    name: String,
    costs: Vec<f64>,
    unit: String,
}

// A page uses a primary key range. No result lookup, gate or replay pays for
// this correction. The cursor and the derived estimates advance together.
pub fn repair_batch_costs(conn: &mut Connection) -> Result<()> {
    original_batches(conn)?;
    split::repair(conn)
}

fn original_batches(conn: &mut Connection) -> Result<()> {
    let mut cursor = match meta::get::<Cursor>(conn, CURSOR)? {
        Some(saved) if saved.families.is_empty() => return Ok(()),
        Some(saved) => saved,
        None => Cursor::start(conn)?,
    };
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(family) = cursor.families.last() {
        let mut select = tx.prepare(
            "SELECT check_name,costs,unit FROM check_costs
             WHERE check_name > max(?1 || ':',?2) AND check_name < ?1 || ';'
             ORDER BY check_name LIMIT ?3",
        )?;
        let mut rows = select.query(params![family, cursor.after, PAGE])?;
        let mut page = Vec::new();
        let mut count = 0;
        while let Some(row) = rows.next()? {
            count += 1;
            cursor.after = row.get(0)?;
            let unit: String = row.get(2)?;
            let raw: String = row.get(1)?;
            let costs: Vec<f64> = serde_json::from_str(&raw)
                .map_err(|e| StoreError::Invalid(format!("stored costs: {e}")))?;
            if costs
                .iter()
                .any(|v| *v >= score::OFF_HOST_MIN_WALL_S * scale(&unit))
            {
                page.push(Prices {
                    name: cursor.after.clone(),
                    costs,
                    unit,
                });
            }
        }
        correct(&tx, family, cursor.through, &mut page)?;
        if count < PAGE {
            cursor.families.pop();
            cursor.after.clear();
        }
    }
    meta::put(&tx, CURSOR, &cursor)?;
    tx.commit()?;
    Ok(())
}

fn scale(unit: &str) -> f64 {
    if unit == "cpu_s" {
        1.0
    } else {
        BILLIONS_PER_CPU_SECOND
    }
}

struct Batch {
    cpu: f64,
    wall: f64,
    instructions: Option<f64>,
    day: i64,
    members: BTreeSet<usize>,
}

fn correct(conn: &Connection, family: &str, through: i64, page: &mut [Prices]) -> Result<()> {
    let mut batches = BTreeMap::<i64, Batch>::new();
    let mut evidence = conn.prepare(
        "SELECT DISTINCT r.id,r.cpu_s,r.wall_s,r.instructions,unixepoch(r.at)/86400
         FROM (SELECT record,machine FROM results WHERE check_name=?1 LIMIT 32) s
         JOIN records r ON r.id=s.record AND r.machine=s.machine
         WHERE r.family=?2 AND r.id<=?3 AND r.wall_s>=?4
           AND EXISTS (SELECT 1 FROM compile_units u WHERE u.record=r.id AND u.mode='run'
               AND instr(?1,?2||':'||u.crate_name||'::')=1)",
    )?;
    for (index, p) in page.iter().enumerate() {
        let mut rows =
            evidence.query(params![p.name, family, through, score::OFF_HOST_MIN_WALL_S])?;
        while let Some(row) = rows.next()? {
            let cpu = row.get(1)?;
            let wall = row.get(2)?;
            if score::is_off_host(cpu, wall, 1) {
                continue;
            }
            let batch = batches.entry(row.get(0)?).or_insert(Batch {
                cpu,
                wall,
                instructions: row.get(3)?,
                day: row.get(4)?,
                members: BTreeSet::new(),
            });
            batch.members.insert(index);
        }
    }
    for batch in batches.values() {
        for unit in ["cpu_s", "instructions"] {
            // The command counter can cover just the driver. A CPU-equivalent
            // estimate keeps the work of its child test processes in the price.
            let driver = if unit == "cpu_s" {
                batch.cpu
            } else {
                batch.instructions.unwrap_or(0.0) / 1e9
            };
            let total = driver.max(batch.cpu * scale(unit));
            for copied in [batch.wall * scale(unit), driver] {
                let members = batch
                    .members
                    .iter()
                    .copied()
                    .filter(|&i| page[i].unit == unit && page[i].costs.contains(&copied))
                    .collect::<Vec<_>>();
                #[allow(clippy::cast_precision_loss)]
                let n = members.len() as f64;
                // Their sum must be impossible for this local command. Only
                // confirmed copies share its CPU, so missing siblings can
                // overestimate their price but cannot undercharge the batch.
                if members.len() < 2 || n * copied <= total {
                    continue;
                }
                for index in members {
                    let p = &mut page[index];
                    if let Some(sample) =
                        p.costs.iter_mut().find(|v| v.to_bits() == copied.to_bits())
                    {
                        *sample = total / n;
                        let raw = serde_json::to_string(&p.costs).expect("finite costs");
                        conn.execute(
                            "UPDATE check_costs SET costs=?2,median=?3,
                             day_median=CASE WHEN day>?4 AND day_unit=unit AND day_median=?5 THEN ?6 ELSE day_median END
                             WHERE check_name=?1",
                            params![p.name,raw,super::median(&p.costs),batch.day,copied,total/n])?;
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub;
    fn record(conn: &Connection, id: i64, wall: f64, cpu: f64, n: u32, copied: f64) {
        conn.execute(
            "INSERT INTO records (id,machine,verb,class,family,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
             VALUES (?1,'m-1','test','agent','suite',0,?2,?3,0,'abcdef','2026-12-12T00:00:00Z')",
            params![id,wall,cpu]).unwrap();
        conn.execute("INSERT INTO compile_units (record,crate_name,mode,cpu_s,rebuilt) VALUES (?1,'pkg::all','run',?2,0)",params![id,cpu]).unwrap();
        for i in 0..n {
            let name = format!("suite:pkg::all::{id}::{i}");
            conn.execute("INSERT INTO results (check_name,hash,outcome,machine,record,at,last_lookup)
                        VALUES (?1,'input','pass','m-1',?2,'2026-12-12T00:00:00Z','2026-12-12T00:00:00Z')",params![name,id]).unwrap();
            hub::checks::add_cost(conn, &name, copied, "cpu_s", 20_799).unwrap();
        }
    }

    #[test]
    fn a_duplicate_floor_needs_local_batch_evidence_and_changes_no_result() {
        let mut conn = hub::open_in_memory().unwrap();
        record(&conn, 1, 588.574_766_766, 934.873_744, 232, 588.574_766_766);
        record(&conn, 2, 120.0, 1.0, 4, 120.0); // guest
        record(&conn, 3, 12.0, 30.0, 2, 12.0); // genuine parallel processes
        record(&conn, 4, 120.0, 30.0, 1, 120.0); // no peers
        record(&conn, 5, 90.0, 155.0, 5, 155.0); // old sub-millisecond report
        let floor = 201.567_462 * BILLIONS_PER_CPU_SECOND;
        record(&conn, 6, 201.567_462, 148.123_955_375, 490, floor);
        conn.execute("UPDATE records SET instructions=17589972042 WHERE id=6", [])
            .unwrap();
        conn.execute("UPDATE check_costs SET unit='instructions' WHERE check_name LIKE 'suite:pkg::all::6::%'",[]).unwrap();
        hub::checks::add_cost(&conn, "suite:pkg::all::6::0", 1.0, "instructions", 20_800).unwrap();
        repair_batch_costs(&mut conn).unwrap();
        repair_batch_costs(&mut conn).unwrap();
        let price = |name: &str| {
            conn.query_row(
                "SELECT median FROM check_costs WHERE check_name=?1",
                [name],
                |r| r.get::<_, f64>(0),
            )
            .unwrap()
        };
        for (id, expected) in [
            (1, 934.873_744 / 232.0),
            (2, 120.0),
            (3, 12.0),
            (4, 120.0),
            (5, 31.0),
        ] {
            assert!((price(&format!("suite:pkg::all::{id}::0")) - expected).abs() < 1e-9);
        }
        let corrected = 148.123_955_375 * BILLIONS_PER_CPU_SECOND / 490.0;
        assert!((price("suite:pkg::all::6::1") - corrected).abs() < 1e-9);
        assert!((price("suite:pkg::all::6::0") - f64::midpoint(1.0, corrected)).abs() < 1e-9);
        let total: f64 = conn
            .query_row(
                "SELECT sum(median) FROM check_costs WHERE check_name LIKE 'suite:pkg::all::1::%'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!((total - 934.873_744).abs() < 1e-7);
        let untouched: i64 = conn
            .query_row(
                "SELECT count(*) FROM results WHERE outcome='pass' AND record=1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(untouched, 232);
    }
}
