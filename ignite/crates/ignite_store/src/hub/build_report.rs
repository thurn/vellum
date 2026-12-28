//! Read-only attribution of build costs. One build can contain several
//! compile units, so count commits and sum build CPU before joining them.

use ignite_core::protocol::builds::{BuildCost, BuildReport, CrateCost};
use ignite_core::time::Timestamp;
use rusqlite::{Connection, params};

use crate::{Result, StoreError};

fn names(values: &[String]) -> Result<String> {
    serde_json::to_string(values).map_err(|e| StoreError::Invalid(e.to_string()))
}

pub enum Scope<'a> {
    Fleet,
    Family(Vec<String>),
    Gate {
        product: &'a str,
        crates: &'a [String],
    },
}

/// The builds that check commands did not make, by the reason each would have had, under the
/// same filters as the builds themselves. Each skip is priced at the mean CPU of the same
/// product's builds for the same reason in the window, since a build that never ran has no
/// cost of its own; a product with no such build prices its skips at zero.
fn skipped(
    conn: &Connection,
    (start, end): (&str, &str),
    filter: Option<&str>,
    gate: bool,
) -> Result<Vec<BuildCost>> {
    let mut query = conn.prepare_cached(
        "WITH chosen AS (
             SELECT verb, family, COALESCE(NULLIF(TRIM(build_reason), ''), 'unattributed') AS reason,
                    cpu_s, at, id, NULLIF(TRIM(operation_id), '') AS operation
               FROM records
              WHERE at BETWEEN ?1 AND ?2 AND verb IN ('build', 'build-skipped')
                AND (?3 IS NULL OR family IN (SELECT value FROM json_each(?3)))
                AND (NOT ?4 OR (class = 'land' AND NULLIF(TRIM(commit_sha), '') IS NOT NULL))
         ), mean AS (
             SELECT family, reason, AVG(cpu_s) AS cpu_s FROM chosen
              WHERE verb = 'build' GROUP BY family, reason
         ), skips AS (
             SELECT s.reason, COALESCE(m.cpu_s, 0) AS cpu_s, s.operation,
                    ROW_NUMBER() OVER (PARTITION BY s.reason
                        ORDER BY s.operation IS NULL, s.at DESC, s.id DESC) AS position
               FROM chosen s LEFT JOIN mean m ON m.family = s.family AND m.reason = s.reason
              WHERE s.verb = 'build-skipped'
         )
         SELECT reason, COUNT(*), TOTAL(cpu_s), MAX(operation) FILTER (WHERE position = 1)
           FROM skips GROUP BY reason ORDER BY 3 DESC, 1",
    )?;
    query
        .query_map(params![start, end, filter, gate], |row| {
            Ok(BuildCost {
                reason: row.get(0)?,
                builds: row.get(1)?,
                cpu_s: row.get(2)?,
                recent_operation_id: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()
        .map_err(Into::into)
}

/// Count the products of one family, all products, or only landing builds of
/// a named product. An empty family must never expand to the whole fleet.
pub fn read(
    conn: &Connection,
    since: Timestamp,
    now: Timestamp,
    scope: Scope<'_>,
) -> Result<BuildReport> {
    let (products, gate) = match scope {
        Scope::Fleet => (None, None),
        Scope::Family(products) => (Some(products), None),
        Scope::Gate { product, crates } => {
            (Some(vec![product.to_owned()]), Some((product, crates)))
        }
    };
    let start = since.to_string();
    let end = now.to_string();
    let filter = products.as_deref().map(names).transpose()?;
    let mut query = conn.prepare_cached(
        "WITH selected AS (
             SELECT CASE WHEN build_reason IN ('edited-package','workspace-typecheck',
                            'downstream-check','recheck','repeated-inputs','tip-candidate','audit','prebuild') THEN build_reason
                         ELSE 'unattributed' END AS reason,
                    cpu_s, at, id, NULLIF(TRIM(operation_id), '') AS operation
               FROM records
              WHERE at BETWEEN ?1 AND ?2 AND verb = 'build'
                AND (?3 IS NULL OR family IN (SELECT value FROM json_each(?3)))
                AND (NOT ?4 OR (class = 'land' AND NULLIF(TRIM(commit_sha), '') IS NOT NULL))
         ), ranked AS (
             SELECT reason, cpu_s, operation,
                    ROW_NUMBER() OVER (PARTITION BY reason
                        ORDER BY operation IS NULL, at DESC, id DESC) AS position
               FROM selected
         )
         SELECT reason, COUNT(*), TOTAL(cpu_s), MAX(operation) FILTER (WHERE position = 1)
           FROM ranked GROUP BY reason ORDER BY 3 DESC, 1",
    )?;
    let reasons = query
        .query_map(params![start, end, filter, gate.is_some()], |row| {
            Ok(BuildCost {
                reason: row.get(0)?,
                builds: row.get(1)?,
                cpu_s: row.get(2)?,
                recent_operation_id: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let skipped = skipped(conn, (&start, &end), filter.as_deref(), gate.is_some())?;
    let mut report = BuildReport {
        products: products.unwrap_or_default(),
        reasons,
        skipped,
        ..BuildReport::default()
    };
    if let Some((product, crates)) = gate {
        (report.gate_commits, report.gate_builds, report.builds_with_units) = conn.query_row(
            "SELECT COUNT(DISTINCT commit_sha), COUNT(*),
                    COUNT(*) FILTER(WHERE EXISTS(SELECT 1 FROM compile_units u WHERE u.record = r.id))
               FROM records r
             WHERE at BETWEEN ?1 AND ?2 AND verb = 'build' AND class = 'land' AND family = ?3 AND NULLIF(TRIM(commit_sha), '') IS NOT NULL",
            params![start, end, product], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        )?;
        let filter = (!crates.is_empty()).then(|| names(crates)).transpose()?;
        let mut query = conn.prepare_cached(
            "SELECT u.crate_name, TOTAL(u.cpu_s)
               FROM records r JOIN compile_units u ON u.record = r.id
              WHERE r.at BETWEEN ?1 AND ?2 AND r.verb = 'build'
                AND r.class = 'land' AND r.family = ?3 AND u.mode = 'build' AND NULLIF(TRIM(r.commit_sha), '') IS NOT NULL
                AND (?4 IS NULL OR u.crate_name IN (SELECT value FROM json_each(?4)))
              GROUP BY u.crate_name ORDER BY 2 DESC, 1 LIMIT 1025"
        )?;
        report.crates = query
            .query_map(params![start, end, product, filter], |row| {
                Ok(CrateCost {
                    crate_name: row.get(0)?,
                    cpu_s: row.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        report.truncated = report.crates.len() > 1024;
        report.crates.truncate(1024);
    }
    Ok(report)
}
