//! A test process and the command that launched the whole suite have different
//! runtimes. Only compare CPU and elapsed time measured at the same scope.

use ignite_core::protocol::hub::NewResult;
use ignite_core::score;
use ignite_store::StoreError;
use rusqlite::{Connection, OptionalExtension};

const BILLION: f64 = 1e9;

#[allow(clippy::cast_precision_loss)]
pub(super) fn record_cost(
    conn: &Connection,
    result: &NewResult,
) -> Result<Option<(f64, &'static str)>, StoreError> {
    let cost = result.cost;
    let measured = |cpu_s: f64, wall_s: f64| {
        cost.instructions.map_or_else(
            || {
                (
                    score::effective_cost_cpu_s(cpu_s, wall_s, cost.shared_by),
                    "cpu_s",
                )
            },
            |count| {
                (
                    score::effective_cost_billions(
                        count as f64 / BILLION,
                        cpu_s,
                        wall_s,
                        cost.shared_by,
                    ),
                    "instructions",
                )
            },
        )
    };
    if let Some(ns) = cost.test_cpu_ns {
        return Ok(Some(measured(ns as f64 / BILLION, 0.0)));
    }
    let cpu = cost.cpu_ms as f64 / 1000.0;
    if cost.wall_ms > 0 {
        return Ok(Some(measured(cpu, cost.wall_ms as f64 / 1000.0)));
    }
    let id = i64::try_from(result.record.0).unwrap_or(i64::MAX);
    let command = conn
        .prepare_cached("SELECT instructions, cpu_s, wall_s FROM records WHERE id = ?1")?
        .query_row([id], |row| {
            Ok((
                row.get::<_, Option<f64>>(0)?,
                row.get::<_, f64>(1)?,
                row.get::<_, f64>(2)?,
            ))
        })
        .optional()?;
    let (_, total, wall) = command.unwrap_or((None, 0.0, 0.0));
    if cost.instructions.is_some() || cost.cpu_ms > 0 || cost.shared_by > 0 {
        // Legacy per-process reports lacked a wall time. A whole-command
        // floor applies only if that command itself ran off host.
        let wall_share = if cost.shared_by == 0 && !score::is_off_host(total, wall, 1) {
            0.0
        } else {
            wall / f64::from(cost.shared_by.max(1))
        };
        return Ok(Some(measured(cpu, wall_share)));
    }
    // Legacy reports rounded a local test below half a millisecond to zero.
    // Without its binary in this record, that zero might mean no measurement.
    if command.is_some()
        && !score::is_off_host(total, wall, 1)
        && conn
            .prepare_cached(
                "SELECT EXISTS(SELECT 1 FROM compile_units u JOIN records r ON r.id=u.record
          WHERE u.record=?1 AND u.mode='run' AND instr(?2,r.family||':'||u.crate_name||'::')=1)",
            )?
            .query_row(rusqlite::params![id, result.key.check.as_str()], |r| {
                r.get::<_, bool>(0)
            })?
    {
        return Ok(Some((0.000_5, "cpu_s")));
    }
    Ok(
        command.map(|(instructions, cpu_s, wall_s)| match instructions {
            Some(count) => (
                score::effective_cost_billions(count / BILLION, cpu_s, wall_s, 1),
                "instructions",
            ),
            None => (score::effective_cost_cpu_s(cpu_s, wall_s, 1), "cpu_s"),
        }),
    )
}
