//! The candidate and the last verified master are separate from rolling coverage.
use super::super::tips::short;
use super::{Connection, ReadError, Timestamp, age, esc};
use ignite_core::tipround::native::Coverage;
use ignite_core::tipround::shared::Status;
use ignite_store::hub::candidate_round;
use rusqlite::OptionalExtension;

pub(super) fn lines(
    conn: &Connection,
    now: Timestamp,
    rows: &[Coverage],
) -> Result<Vec<String>, ReadError> {
    let last = last_promotion(conn, now)?;
    let status = candidate_round::status(conn)?;
    let mut lines = match status.as_ref().filter(|status| status.train.is_some()) {
        Some(status) => train_lines(conn, status, now, &last)?,
        None => vec![candidate_line(status.as_ref(), &last)],
    };
    if conn.table_exists(None, "harness_advisories")? {
        let mut seen = conn.prepare_cached(
            "SELECT a.prefix, a.platform, json_extract(a.key_json,'$.check'),
                    json_extract(a.key_json,'$.hash'), a.detail
             FROM harness_advisories a WHERE a.prefix=(
               SELECT prefix_sha FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1)
             ORDER BY a.at DESC LIMIT 5",
        )?;
        let mut rows = seen.query([])?;
        while let Some(row) = rows.next()? {
            let value = |index: usize| row.get::<_, String>(index);
            lines.push(format!(
                "Harness advisory observed at {} · {} · {} · input {} · {}",
                commit_label(&value(0)?),
                esc(&value(1)?),
                esc(&value(2)?),
                commit_label(&value(3)?),
                esc(&value(4)?)
            ));
        }
    }
    for grant in ignite_store::hub::tip_coverage::waiver::active(conn, now)? {
        let remaining = grant.expires_at.seconds_since(now).div_euclid(60.0);
        lines.push(format!("Native waiver · {} · {} · expires in {remaining:.0} min · missing proof recorded by {}",
            esc(&grant.scope),grant.platform,esc(&grant.actor)));
    }
    smoke(&mut lines, rows, now);
    for row in rows.iter().filter(|r| r.rotation) {
        lines.push(format!("Nightly rotation · {}", badge(row, now)));
    }
    let mut daily = rows
        .iter()
        .filter(|r| !r.rotation && !is_smoke(r))
        .peekable();
    if daily.peek().is_none() {
        return Ok(lines);
    }
    lines.push(
        "<strong>Daily sweeps</strong> · each looks for bugs until its CPU budget is spent, and \
         nothing waits for one"
            .to_owned(),
    );
    lines.extend(daily.map(|row| badge(row, now)));
    Ok(lines)
}

/// While a release train runs, the legacy candidate fields stay empty, so the section reports the
/// train instead, in the words `ignite fleet` uses: its phase, cut, head, blocker, boundaries
/// and the evidence each host still owes.
fn train_lines(
    conn: &Connection,
    status: &Status,
    now: Timestamp,
    last: &str,
) -> Result<Vec<String>, ReadError> {
    let report = ignite_store::hub::train::report(conn, Some(&status.policy), now)?;
    let mut lines: Vec<String> = report
        .map(|report| report.lines())
        .unwrap_or_default()
        .iter()
        .map(|line| esc(line.trim_start()))
        .collect();
    match lines.first_mut() {
        Some(first) => *first = format!("<strong>{first}</strong>"),
        None => lines.push("<strong>No release train has been cut.</strong>".into()),
    }
    let mut chars = last.chars();
    let last: String = chars
        .next()
        .map(|first| first.to_ascii_uppercase())
        .into_iter()
        .chain(chars)
        .collect();
    lines.insert(1, last);
    Ok(lines)
}

/// The legacy candidate round: what it checks or waits for, and the last master promotion.
fn candidate_line(status: Option<&Status>, last: &str) -> String {
    let state = status.map_or_else(
        || "unavailable".into(),
        |status| {
            if let Some(blocked) = &status.blocked {
                format!("blocked · {}", esc(blocked))
            } else if let Some(pin) = &status.pinned {
                format!(
                    "checking {} · {} platforms finished",
                    commit_label(pin.as_str()),
                    status.completed.len()
                )
            } else if status.waiting > 0 {
                format!("{} landings waiting", status.waiting)
            } else {
                "no pending candidate".to_owned()
            }
        },
    );
    format!("<strong>Candidate</strong> · {state} · {last}")
}

fn badge(row: &Coverage, now: Timestamp) -> String {
    let schedule = &row.schedule;
    let family = &schedule.family;
    let platform = schedule.platform.as_str();
    let host = schedule.host.as_deref().unwrap_or("no eligible host");
    let verified = row.last_result.map_or_else(
        || "no result yet".to_owned(),
        |at| format!("last result {} ago", age(now, Some(&at.to_string()))),
    );
    let status = match (&row.paused, row.budget_left_s()) {
        (Some(ticket), _) => format!(" · paused until {} closes", esc(ticket.as_str())),
        (None, Some(left)) if row.target.is_some() => {
            format!(" · {:.0} CPU min left today", left / 60.0)
        }
        _ => String::new(),
    };
    let current = row.target.as_ref().map_or_else(String::new, |target| {
        format!(" · checking {}", commit_label(target.as_str()))
    });
    let failure = row
        .failure
        .as_ref()
        .map_or_else(String::new, |reason| format!(" · {reason}"));
    let found = match row.found {
        0 => String::new(),
        n => format!(" · {n} found a fault"),
    };
    format!(
        "{} · {platform} · {} · {verified} · {}/{} passed in the latest run{found}{current}{}{status}",
        esc(family),
        esc(host),
        row.passed,
        row.total,
        esc(&failure)
    )
}

fn commit_label(sha: &str) -> String {
    format!(
        r#"<span class="c-mono" title="{}">{}</span>"#,
        esc(sha),
        esc(&short(sha))
    )
}

/// A platform smoke runs more often than daily or draws on the tip reserve when due.
/// Every other sweep is listed under "Daily sweeps".
fn is_smoke(row: &Coverage) -> bool {
    row.schedule.hours < 24 || row.schedule.reserved
}

/// Keep failures and sweeps without a recent pass visible when several platforms run the same schedule.
fn smoke(lines: &mut Vec<String>, rows: &[Coverage], now: Timestamp) {
    let mut by_hours = std::collections::BTreeMap::<u16, Vec<&Coverage>>::new();
    for row in rows.iter().filter(|r| is_smoke(r)) {
        by_hours.entry(row.schedule.hours).or_default().push(row);
    }
    for (hours, group) in by_hours {
        let label = format!("<strong>{hours}h Platform Smoke</strong>");
        let mut current = Vec::new();
        for row in &group {
            if group.len() > 2
                && row.failure.is_none()
                && row.target.is_none()
                && row.verified.is_some()
                && row
                    .passed_at
                    .is_some_and(|at| now.seconds_since(at) <= 3600.0 * f64::from(hours))
            {
                current.push(badge(row, now));
            } else {
                lines.push(format!("{label} · {}", badge(row, now)));
            }
        }
        if !current.is_empty() {
            lines.push(format!(r#"<details class="c-disclosure"><summary>{label} · {}/{} families verified</summary><p>{}</p></details>"#,
                current.len(),group.len(),current.join("</p><p>")));
        }
    }
}

fn last_promotion(conn: &Connection, now: Timestamp) -> Result<String, ReadError> {
    let promoted: Option<(String, String)> = conn
        .query_row(
            "SELECT prefix_sha,promoted_at FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let waived = if conn.table_exists(None, "waived_promotions")? {
        let prefix = promoted.as_ref().map(|(sha, _)| sha.as_str());
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM waived_promotions WHERE prefix_sha=?1)",
            [prefix],
            |r| r.get::<_, bool>(0),
        )?
    } else {
        false
    };
    let mut last = promoted.map_or_else(
        || "no recorded master promotion".to_owned(),
        |(sha, at)| {
            format!(
                "last master promotion {} · {} ago",
                commit_label(&sha),
                age(now, Some(&at))
            )
        },
    );
    if waived {
        last.push_str(" · waived · excluded from qualified throughput");
    }
    Ok(last)
}
