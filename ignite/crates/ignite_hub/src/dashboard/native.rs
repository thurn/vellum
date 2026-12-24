//! The candidate and the last verified master are separate from rolling coverage.
use super::super::tips::short;
use super::{Connection, ReadError, Timestamp, Tone, age, c, esc};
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
    let mut passed = 0_u64;
    let mut total = 0_u64;
    let mut missing = 0;
    for row in rows.iter().filter(|r| !r.rotation && !is_smoke(r)) {
        if row.total == 0 {
            missing += 1;
        }
        total += u64::from(row.total);
        if row
            .measured
            .is_some_and(|at| now.seconds_since(at) <= 86400.0)
        {
            passed += u64::from(row.passed);
        }
    }
    smoke(&mut lines, rows, now);
    for row in rows.iter().filter(|r| r.rotation) {
        lines.push(format!("Nightly rotation · {}", badge(row, now)));
    }
    if rows.is_empty() {
        return Ok(lines);
    }
    if total == 0 && missing == 0 {
        lines.push(
            "<strong>24h Rolling Matrix Coverage</strong> · no scheduled matrices configured"
                .to_owned(),
        );
    } else {
        let pct = if total == 0 {
            "unmeasured".to_owned()
        } else {
            format!(
                "{:.1}% · {passed}/{total}",
                100.0 * passed as f64 / total as f64
            )
        };
        let unknown = if missing > 0 {
            format!(" · {missing} unmeasured families")
        } else {
            String::new()
        };
        lines.push(format!(
            "<strong>24h Rolling Matrix Coverage</strong> · {pct}{unknown}"
        ));
        lines.extend(
            rows.iter()
                .filter(|r| !r.rotation && !is_smoke(r))
                .map(|row| badge(row, now)),
        );
    }
    Ok(lines)
}

/// A card for each coverage schedule whose host repair is overdue, with why its latest attempt
/// did not finish. Its platform stays unverified until the sweep passes or someone records an
/// operator waiver. Only an offline host needs restoring; a sweep that cannot finish on an
/// online host is a fault for its stall ticket. Coverage that is merely in progress or owed is
/// status, shown only on the `tips` page.
pub(super) fn overdue_items(
    conn: &Connection,
    root: &str,
    now: Timestamp,
) -> Result<Vec<(Tone, String)>, ReadError> {
    let link = c::link(&format!("{root}tips#coverage"), "Tips", None, "");
    let mut items = Vec::new();
    for row in ignite_store::hub::tip_coverage::native::active(conn)?
        .iter()
        .filter(|row| row.repair(now))
    {
        let schedule = &row.schedule;
        let online = match schedule.host.as_deref() {
            Some(name) => ignite_store::hub::fleet_settings::host_active(conn, name, now)?,
            None => false,
        };
        let host = schedule.host.as_deref().unwrap_or("no eligible host");
        let action = if online {
            "the host is online, so fix the sweep or record an operator waiver"
        } else {
            "restore the host or record an operator waiver"
        };
        items.push((
            Tone::Red,
            format!(
                "{} coverage on {} is {} overdue on {}: {action}. {} ({link})",
                esc(&schedule.family),
                schedule.platform.as_str(),
                esc(&age(now, Some(&row.due.to_string()))),
                esc(host),
                esc(&row.why_unfinished(now)),
            ),
        ));
    }
    Ok(items)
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
    let verified = match (&row.verified, row.passed_at) {
        (Some(commit), Some(at)) => format!(
            "verified master {} · {} ago",
            commit_label(commit.as_str()),
            age(now, Some(&at.to_string()))
        ),
        _ => "no verified master".to_owned(),
    };
    let status = if row.repair(now) {
        " · host repair overdue, offline platforms require an operator waiver"
    } else if row.reserve(now) && !row.schedule.cloud && row.schedule.host.is_some() {
        " · one core reserved for the next attempt"
    } else {
        ""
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
        "{} · {platform} · {} · {verified} · {}/{} passed{found}{current}{}{status}",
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
/// Everything else daily is a matrix measured by its rolling coverage.
fn is_smoke(row: &Coverage) -> bool {
    row.schedule.hours < 24 || row.schedule.reserved
}

/// Keep failures and overdue hosts visible when several platforms run the same schedule.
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
