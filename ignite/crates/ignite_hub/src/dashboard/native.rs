//! The candidate and the last verified master are separate from rolling coverage.
use super::{Connection, ReadError, Timestamp, age, esc};
use ignite_core::tipround::native::Coverage;
use ignite_store::hub::candidate_round;
use rusqlite::OptionalExtension;

pub(super) fn lines(
    conn: &Connection,
    now: Timestamp,
    rows: &[Coverage],
) -> Result<Vec<String>, ReadError> {
    let promoted: Option<(String, String)> = conn
        .query_row(
            "SELECT prefix_sha,promoted_at FROM promoted_commits ORDER BY promoted_at DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let last = promoted.map_or_else(
        || "no recorded master promotion".to_owned(),
        |(sha, at)| format!("last master promotion {sha} · {} ago", age(now, Some(&at))),
    );
    let state = candidate_round::status(conn)?.map_or_else(
        || "unavailable".into(),
        |status| {
            if let Some(blocked) = status.blocked {
                format!("blocked · {blocked}")
            } else if let Some(pin) = status.pinned {
                format!(
                    "checking {pin} · {} platforms passed",
                    status.completed.len()
                )
            } else if status.waiting > 0 {
                format!("{} landings waiting", status.waiting)
            } else {
                "no pending candidate".to_owned()
            }
        },
    );
    let mut lines = vec![format!(
        "<strong>Candidate</strong> · {} · {}",
        esc(&state),
        esc(&last)
    )];
    let mut passed = 0_u64;
    let mut total = 0_u64;
    let mut missing = 0;
    for row in rows.iter().filter(|r| r.schedule.hours >= 24) {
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
    for row in rows.iter().filter(|r| r.schedule.hours < 24) {
        lines.push(format!(
            "<strong>{}h Platform Smoke</strong> · {}",
            row.schedule.hours,
            badge(row, now)
        ));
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
                .filter(|r| r.schedule.hours >= 24)
                .map(|row| badge(row, now)),
        );
    }
    Ok(lines)
}

fn badge(row: &Coverage, now: Timestamp) -> String {
    let schedule = &row.schedule;
    let family = &schedule.family;
    let platform = schedule.platform.as_str();
    let host = schedule.host.as_deref().unwrap_or("no eligible host");
    let verified = match (&row.verified, row.passed_at) {
        (Some(commit), Some(at)) => format!(
            "verified master {commit} · {} ago",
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
    let current = row
        .target
        .as_ref()
        .map_or_else(String::new, |target| format!(" · checking {target}"));
    let failure = row
        .failure
        .as_ref()
        .map_or_else(String::new, |reason| format!(" · {reason}"));
    esc(&format!(
        "{family} · {platform} · {host} · {verified} · {}/{} passed{current}{failure}{status}",
        row.passed, row.total
    ))
}
