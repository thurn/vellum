//! A queued or interrupted sample is outside both the numerator and the denominator.
//! Weight each observed family and platform by its omitted population at that promotion.
use super::{invalid, policy};
use crate::Result;
use ignite_core::explore::AuditReply;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::time::Timestamp;
use rusqlite::Connection;

pub(super) fn read(conn: &Connection, reply: &mut AuditReply, now: Timestamp) -> Result<()> {
    (
        reply.samples,
        reply.sampled_failures,
        reply.sampled_population,
        reply.weighted_failure_rate,
    ) = conn.query_row(
        "WITH observed AS (
            SELECT s.id,s.family,s.platform,s.commit_sha,s.population,r.outcome
            FROM audit_samples s JOIN audit_runs r ON r.id=(
                SELECT min(id) FROM audit_runs WHERE sample=s.id AND outcome IS NOT NULL
            ) WHERE s.completed=1
        ), strata AS (
            SELECT count(*) draws,sum(outcome='fail') failures,max(population) pop
            FROM observed GROUP BY family,platform,commit_sha
        ) SELECT coalesce(sum(draws),0), coalesce(sum(failures),0), coalesce(sum(pop),0),
                 total(1.0*pop*failures/draws)/sum(pop) FROM strata",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    reply.drawn = conn.query_row(
        "SELECT count(*) FROM audit_samples WHERE commit_sha=(
            SELECT prefix_sha FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1)",
        [],
        |r| r.get(0),
    )?;
    let recent = &mut reply.recent;
    (
        recent.executed,
        recent.cpu_s,
        recent.unstarted,
        recent.stopped,
    ) = conn.query_row(
        "SELECT coalesce(sum(outcome IS NOT NULL),0),
            total(CASE WHEN outcome IS NOT NULL THEN cpu_s END),
            coalesce(sum(finished_at IS NOT NULL AND outcome IS NULL AND coalesce(cpu_s,0)=0
                AND stopped=0),0),
            coalesce(sum(finished_at IS NOT NULL AND outcome IS NULL AND (cpu_s>0 OR stopped=1)),0)
        FROM audit_runs WHERE ticket IS NULL AND assigned_at>?1",
        [now.plus_seconds(-86_400.).to_string()],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    reply.debt_cpu_s = conn.query_row(
        "SELECT total(max(0,value)) FROM audit_balances, json_each(state,'$.due')",
        [],
        |r| r.get(0),
    )?;
    Ok(())
}

/// Each confirmed product defect carries at most one credit per named case.
/// A credit affects prioritization only. It never supplies a run or a pass.
pub(super) fn credits(conn: &Connection, reply: &mut AuditReply) -> Result<()> {
    let mut query = conn.prepare(
        "SELECT DISTINCT reproducer,ticket,confirmed_at FROM audit_discoveries
        WHERE reproducer IS NOT NULL AND confirmed_at IS NOT NULL AND fixing_commit IS NOT NULL",
    )?;
    for row in query.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })? {
        let (check, ticket, time) = row?;
        reply.credits.push((
            CheckName::new(check).map_err(|e| invalid(&e))?,
            TicketId::new(ticket).map_err(|e| invalid(&e))?,
            Timestamp::parse(&time).map_err(|e| invalid(&e))?,
        ));
    }
    Ok(())
}

/// The first candidate containing the fix owes the exact new regression case.
pub(in crate::hub) fn graduates(conn: &Connection, history: &[Commit]) -> Result<Vec<CheckName>> {
    if !policy(conn)?.enabled() {
        return Ok(Vec::new());
    }
    let mut query = conn.prepare(
        "SELECT DISTINCT reproducer FROM audit_discoveries
        WHERE reproducer IS NOT NULL AND confirmed_at IS NOT NULL
        AND fixing_commit IN (SELECT value FROM json_each(?1))",
    )?;
    let pins = serde_json::to_string(history).map_err(|e| invalid(&e))?;
    query
        .query_map([pins], |r| r.get::<_, String>(0))?
        .map(|name| CheckName::new(name?).map_err(|e| invalid(&e)))
        .collect()
}
