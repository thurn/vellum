//! Weekly proposals are evidence for a deletion ticket. A proposal never
//! switches a check off or supplies proof that the check was deleted.
use super::{
    Connection, Filing, RemedyOutcome, Result, Rules, Signature, TicketFields, TicketType,
    Timestamp, filing, meta, params,
};
use ignite_core::tipround::shared::Policy;
use ignite_store::hub::retirements;
use std::collections::{BTreeMap, BTreeSet};

const MARK: &str = "upkeep.deletion_week";
const DAY: f64 = 86400.;
const WEEK: f64 = 7. * DAY;

type Batch = BTreeMap<String, String>;

fn collect(
    conn: &Connection,
    policy: &Policy,
    rules: &Rules,
    now: Timestamp,
    since: &str,
) -> Result<BTreeMap<String, Batch>> {
    let mut query=conn.prepare(
        "WITH eligible(name,reason) AS (
            SELECT check_name,'candidate switched it off' FROM check_state_changes
            WHERE state='off' AND actor='candidate' AND at>?1 AND at<=?2
          UNION
            SELECT check_name,'repeated test repairs without a product catch'
            FROM check_fix_history WHERE at>=?3 AND at<=?2
            GROUP BY check_name HAVING count(DISTINCT CASE WHEN outcome='test-only' AND source IN ('regression','gate') THEN close_seq END)>=2
            AND sum(outcome='product')=0
          UNION
            SELECT check_name,'60 days of nightly rotation without a failure'
            FROM nightly_streak WHERE first_pass<=?4 AND last_pass>=?5 AND last_pass<=?2
            AND julianday(last_pass)-julianday(first_pass)>=60
        )
        SELECT c.family,c.name,group_concat(e.reason,', ') FROM eligible e
          JOIN checks c ON c.name=e.name AND c.kind='regression'
        WHERE NOT EXISTS (SELECT 1 FROM check_retirements r WHERE r.check_name=c.name)
          AND NOT EXISTS (SELECT 1 FROM deletion_batch b JOIN tickets t ON t.id=b.ticket
            WHERE b.check_name=c.name AND b.settled IS NULL AND (t.status!='closed' OR t.landed IS NOT NULL))
        GROUP BY c.family,c.name ORDER BY c.family,c.name")?;
    let mut result: BTreeMap<String, Batch> = BTreeMap::new();
    let rows = query.query_map(
        params![
            since,
            now.to_string(),
            now.plus_seconds(-30. * DAY).to_string(),
            now.plus_seconds(-60. * DAY).to_string(),
            now.plus_seconds(-2. * DAY).to_string()
        ],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        },
    )?;
    for row in rows {
        let (family, name, reason) = row?;
        if rules.is_protected(&name)
            || policy.builds.contains(&family)
            || policy
                .preserve_prefixes
                .iter()
                .any(|prefix| name.starts_with(prefix))
            || (reason.starts_with("60 days")
                && !reason.contains(',')
                && !policy.rotation.contains(&family))
        {
            continue;
        }
        result.entry(family).or_default().insert(name, reason);
    }
    for (family, batch) in &mut result {
        if policy.behavior_paths.contains(family) {
            preserve_behavior(conn, family, batch, now)?;
        }
    }
    Ok(result)
}

fn behavior(name: &str) -> Option<(&str, &str)> {
    let mut pieces = name.split_once(':')?.1.split('/');
    let subject = pieces.next()?.trim();
    let case = pieces.next()?.trim();
    (!subject.is_empty() && !case.is_empty()).then_some((subject, case))
}

/// All variants of the same case count as one behavior. A surviving
/// behavior must have run independently outside the scoped landing gate.
/// A failure, a stale name or another pending deletion cannot protect it.
fn preserve_behavior(
    conn: &Connection,
    family: &str,
    batch: &mut Batch,
    now: Timestamp,
) -> Result<()> {
    let mut stmt=conn.prepare("SELECT DISTINCT c.name FROM checks c JOIN check_run_days r ON r.check_name=c.name
        WHERE c.family=?1 AND c.state!='off' AND r.day>=?2 AND r.stage IN ('tipbefore','tipafter')
         AND r.runs>r.failures
         AND NOT EXISTS (SELECT 1 FROM deletion_batch b WHERE b.settled IS NULL AND b.check_name=c.name)
         AND NOT EXISTS (SELECT 1 FROM check_retirements t WHERE t.check_name=c.name)")?;
    let mut surviving = BTreeMap::<String, BTreeSet<String>>::new();
    for row in stmt.query_map(params![family, now.plus_seconds(-WEEK).day()], |r| {
        r.get::<_, String>(0)
    })? {
        let name = row?;
        if let Some((subject, case)) = behavior(&name)
            && !batch.contains_key(&name)
        {
            surviving
                .entry(subject.to_owned())
                .or_default()
                .insert(case.to_owned());
        }
    }
    batch.retain(|name, _| {
        behavior(name).is_some_and(|(subject, case)| {
            surviving
                .get(subject)
                .is_some_and(|cases| cases.iter().any(|other| other != case))
        })
    });
    Ok(())
}

pub(super) fn file_due(
    conn: &mut Connection,
    rules: &Rules,
    policy: &Policy,
    now: Timestamp,
) -> Result<RemedyOutcome> {
    let mut outcome = RemedyOutcome::default();
    let last = meta::mark(conn, MARK)?.and_then(|at| Timestamp::parse(&at).ok());
    if last.is_some_and(|at| now.seconds_since(at) < WEEK) {
        return Ok(outcome);
    }
    let since = last.unwrap_or_else(|| now.plus_seconds(-WEEK)).to_string();
    for (family, batch) in collect(conn, policy, rules, now, &since)? {
        if batch.is_empty() {
            continue;
        }
        let mut body = String::from("These checks triggered the weekly deletion criteria.\n");
        for (i, (name, reason)) in batch.iter().enumerate() {
            use std::fmt::Write;
            if i >= 100 || body.len() + name.len() + reason.len() > 16000 {
                let _ = writeln!(
                    body,
                    "\nThis ticket has {} checks in total. Run `ignite flaky deletions <ticket>` with this ticket ID for the complete list.",
                    batch.len()
                );
                break;
            }
            let _ = writeln!(body, "\n- `{name}` — {reason}.");
        }
        let identity = retirements::identities(conn, &family, batch.keys())?;
        let acceptance = "Delete the listed checks and add nothing. Keep a check only by \
            naming a concrete product bug and showing it fail on that bug. Preserve every card, \
            its last behavioral test and all protected checks. Confirm the complete listing \
            before deleting anything.";
        let proposal = Filing {
            signature: Signature::of_subject(&format!("{family}@{since}"), "weekly-deletion"),
            evidence: since.clone(),
            fields: TicketFields {
                title: Some(format!("Delete low-value checks in {family}")),
                body: Some(body),
                acceptance: Some(acceptance.into()),
                ticket_type: Some(TicketType::Chore),
                priority: Some(3),
                labels: Some(vec!["tier:light".into(), format!("check:{family}")]),
                ..TicketFields::default()
            },
            deps: Vec::new(),
            released: false,
            person: false,
            any_machine: false,
        };
        let filed = filing::file_then(conn, &proposal, now, |tx, ticket| {
            let mut insert = tx.prepare(
                "INSERT OR IGNORE INTO deletion_batch(ticket,check_name,reason) VALUES(?1,?2,?3)",
            )?;
            for (check, reason) in &batch {
                insert.execute(params![ticket, check, reason])?;
            }
            retirements::save_identities(tx, &identity)
        })?;
        outcome.filed.push(filed);
    }
    // An interrupted pass can retry the same evidence. A rollback should
    // consider only subsequent repairs for the old per-check remedy.
    conn.execute(
        "UPDATE check_fix_outcomes SET remedy_ticket=NULL
        WHERE source='regression' AND remedy_ticket='' AND at<=?1",
        [now.to_string()],
    )?;
    meta::set_mark(conn, MARK, &now.to_string())?;
    Ok(outcome)
}
