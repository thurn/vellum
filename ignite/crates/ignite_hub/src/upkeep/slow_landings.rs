//! Files one P0 ticket when median landing time jumps to at least twice the prior day's median.
//!
//! Landing time is measured per landed ticket from the start of its first `class = 'land'` record
//! (`at` minus `wall_s` and `queued_s`) after `claimed_at` to `landed_at`, including retries and
//! repairs. Upkeep evaluates the rule at most every ten minutes and files at most one ticket per
//! episode: none while an earlier one is open, and none again until the rule has stayed false for
//! four hours.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use ignite_core::protocol::tickets::{TicketFields, TicketType};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_store::Result;
use ignite_store::hub::meta;
use ignite_store::hub::slow_landings::{self, FamilyTotals, IgniteCommit, LandingSample};

use super::filing::{self, Filed, Filing, HUB_LABEL, UPKEEP};
use super::signature::Signature;

/// The signature category of slow-landing tickets.
pub const CATEGORY: &str = "slow-landings";

/// The `meta` key holding the step's last check time and episode state.
const STATE_KEY: &str = "slow_landings";

/// Evaluate the rule at most once every ten minutes.
pub const CHECK_INTERVAL_SECONDS: f64 = 10.0 * 60.0;

/// The recent window whose median landing time is watched.
pub const RECENT_SECONDS: f64 = 2.0 * 3_600.0;

/// The baseline window immediately before [`RECENT_SECONDS`].
pub const BASELINE_SECONDS: f64 = 24.0 * 3_600.0;

/// How long the rule must stay false before a new episode may file another ticket.
pub const CLEAR_SECONDS: f64 = 4.0 * 3_600.0;

/// How far before the rise to list commits touching `ignite/`, `ignite.toml` or `ignite/checks/`.
const COMMITS_LOOKBACK_SECONDS: f64 = 3.0 * 3_600.0;

const MIN_RECENT_LANDINGS: usize = 8;
const MIN_BASELINE_LANDINGS: usize = 20;
const MIN_RECENT_MEDIAN_MINUTES: f64 = 30.0;
const MIN_RATIO: f64 = 2.0;
const TICKET_ALLOCATION: u32 = 1000;
const TOP_FAMILIES: usize = 5;
const TOP_SLOWEST: usize = 5;
const HOUR_MILLIS: i64 = 3_600_000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct State {
    last_checked: Option<Timestamp>,
    in_episode: bool,
    false_since: Option<Timestamp>,
}

/// Evaluates the slow-landings rule when at least [`CHECK_INTERVAL_SECONDS`] have passed since
/// the last check, filing one P0 ticket at the start of an episode.
pub(super) fn file(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    let mut state = load_state(conn)?;
    if state
        .last_checked
        .is_some_and(|last| now.seconds_since(last) < CHECK_INTERVAL_SECONDS)
    {
        return Ok(Vec::new());
    }
    state.last_checked = Some(now);

    let recent_start = now.plus_seconds(-RECENT_SECONDS);
    let baseline_start = recent_start.plus_seconds(-BASELINE_SECONDS);
    let all = slow_landings::samples(conn, baseline_start, now)?;
    let (baseline, recent): (Vec<&LandingSample>, Vec<&LandingSample>) = all
        .iter()
        .partition(|sample| sample.landed_at < recent_start);

    let baseline_median = median_of(&baseline);
    let recent_median = median_of(&recent);
    let triggered = recent.len() >= MIN_RECENT_LANDINGS
        && baseline.len() >= MIN_BASELINE_LANDINGS
        && recent_median
            .zip(baseline_median)
            .is_some_and(|(rec, base)| rec >= MIN_RECENT_MEDIAN_MINUTES && rec >= base * MIN_RATIO);

    if !triggered {
        if state.in_episode {
            let since = state.false_since.get_or_insert(now);
            if now.seconds_since(*since) >= CLEAR_SECONDS {
                state.in_episode = false;
                state.false_since = None;
            }
        }
        save_state(conn, &state)?;
        return Ok(Vec::new());
    }

    if state.in_episode {
        state.false_since = None;
        save_state(conn, &state)?;
        return Ok(Vec::new());
    }

    if slow_landings::has_open_category(conn, CATEGORY)? {
        state.in_episode = true;
        state.false_since = None;
        save_state(conn, &state)?;
        return Ok(Vec::new());
    }

    let baseline_median = baseline_median.unwrap_or(0.0);
    let recent_median = recent_median.unwrap_or(0.0);
    let rise_start = find_rise_start(&all, recent_start, now, baseline_median);
    let families = slow_landings::family_totals(conn, baseline_start, recent_start, now)?;
    let commits_since = rise_start.plus_seconds(-COMMITS_LOOKBACK_SECONDS);
    let commits = slow_landings::ignite_commits(conn, commits_since, rise_start)?;

    let body = format_body(&Report {
        baseline: &baseline,
        recent: &recent,
        baseline_median,
        recent_median,
        rise_start,
        commits_since,
        families: &families,
        commits: &commits,
    });
    let title = format!(
        "Landings slowed to {recent_median:.0} min median ({baseline_median:.0} min before)"
    );
    let filing = Filing {
        signature: Signature::of_subject(&format!("episode:{now}"), CATEGORY),
        evidence: now.to_string(),
        fields: TicketFields {
            title: Some(title),
            body: Some(body),
            ticket_type: Some(TicketType::Bug),
            priority: Some(0),
            allocation: Some(Some(TICKET_ALLOCATION)),
            labels: Some(vec![HUB_LABEL.to_owned(), "tier:high".to_owned()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: true,
    };
    let ticket = filing::file(conn, UPKEEP, &filing, now)?;
    state.in_episode = true;
    state.false_since = None;
    save_state(conn, &state)?;
    Ok(vec![ticket])
}

fn load_state(conn: &Connection) -> Result<State> {
    let Some(raw) = meta::mark(conn, STATE_KEY)? else {
        return Ok(State::default());
    };
    Ok(serde_json::from_str(&raw).unwrap_or_default())
}

fn save_state(conn: &Connection, state: &State) -> Result<()> {
    let raw = serde_json::to_string(state).map_err(|error| {
        ignite_store::StoreError::Invalid(format!("slow_landings state: {error}"))
    })?;
    meta::set_mark(conn, STATE_KEY, &raw)
}

fn median(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        Some(values[mid])
    } else {
        Some(f64::midpoint(values[mid - 1], values[mid]))
    }
}

fn median_of(samples: &[&LandingSample]) -> Option<f64> {
    let mut mins: Vec<f64> = samples.iter().map(|s| s.minutes).collect();
    median(&mut mins)
}

fn hour_floor(time: Timestamp) -> i64 {
    time.millis().div_euclid(HOUR_MILLIS) * HOUR_MILLIS
}

fn find_rise_start(
    samples: &[LandingSample],
    recent_start: Timestamp,
    now: Timestamp,
    baseline_median: f64,
) -> Timestamp {
    let mut by_hour: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for sample in samples {
        by_hour
            .entry(hour_floor(sample.landed_at))
            .or_default()
            .push(sample.minutes);
    }
    let is_elevated = |hour: i64| -> bool {
        let Some(values) = by_hour.get(&hour) else {
            return false;
        };
        let mut copy = values.clone();
        median(&mut copy)
            .is_some_and(|m| m >= MIN_RECENT_MEDIAN_MINUTES && m >= baseline_median * MIN_RATIO)
    };

    let recent_hour = hour_floor(recent_start);
    let now_hour = hour_floor(now);
    let mut latest = None;
    let mut h = now_hour;
    while h >= recent_hour {
        if is_elevated(h) {
            latest = Some(h);
            break;
        }
        h -= HOUR_MILLIS;
    }
    let Some(mut start) = latest else {
        return Timestamp::from_millis(recent_hour);
    };
    while is_elevated(start - HOUR_MILLIS) {
        start -= HOUR_MILLIS;
    }
    Timestamp::from_millis(start)
}

fn pacific_text(time: Timestamp) -> String {
    format!("{} Pacific", local_text(time, pacific_offset_minutes(time)))
}

struct Report<'a> {
    baseline: &'a [&'a LandingSample],
    recent: &'a [&'a LandingSample],
    baseline_median: f64,
    recent_median: f64,
    rise_start: Timestamp,
    commits_since: Timestamp,
    families: &'a [FamilyTotals],
    commits: &'a [IgniteCommit],
}

fn format_body(report: &Report<'_>) -> String {
    let rise_text = pacific_text(report.rise_start);
    let ratio = if report.baseline_median > 0.0 {
        format!("{:.1}x", report.recent_median / report.baseline_median)
    } else {
        "n/a".to_owned()
    };

    let mut body = format!(
        "Median landing time jumped from {:.1} minutes ({} landings in the prior \
         24 hours) to {:.1} minutes ({} landings in the last 2 hours, {ratio}). \
         The rise began in the {rise_text} hour.\n\n",
        report.baseline_median,
        report.baseline.len(),
        report.recent_median,
        report.recent.len(),
    );

    write_cloud_vs_fleet(&mut body, report.baseline, report.recent);
    write_family_growth(
        &mut body,
        report.families,
        report.baseline.len(),
        report.recent.len(),
    );
    write_slowest(&mut body, report.recent);
    write_commits(
        &mut body,
        report.commits,
        report.commits_since,
        report.rise_start,
        &rise_text,
    );

    body.push_str(
        "\nFind the cause of the jump and fix or revert it. Look at gaps between a landing's \
         records as well, because a stall may record nothing.",
    );
    body
}

fn write_cloud_vs_fleet(body: &mut String, baseline: &[&LandingSample], recent: &[&LandingSample]) {
    body.push_str("Cloud vs fleet landings:\n");
    for (label, cloud) in [("cloud", true), ("fleet", false)] {
        let base_part: Vec<&LandingSample> = baseline
            .iter()
            .copied()
            .filter(|s| s.is_cloud == cloud)
            .collect();
        let rec_part: Vec<&LandingSample> = recent
            .iter()
            .copied()
            .filter(|s| s.is_cloud == cloud)
            .collect();
        let _ = writeln!(
            body,
            "- {label}: {} -> {}",
            format_group(&base_part),
            format_group(&rec_part),
        );
    }
}

fn write_family_growth(
    body: &mut String,
    families: &[FamilyTotals],
    baseline_n: usize,
    recent_n: usize,
) {
    body.push_str(
        "\nCheck families and `land:` waits with the largest growth (minutes per landing):\n",
    );
    let mut growth: Vec<(&str, f64, f64, f64)> = families
        .iter()
        .map(|row| {
            let base_m = row.baseline_s / 60.0 / baseline_n as f64;
            let rec_m = row.recent_s / 60.0 / recent_n as f64;
            (row.family.as_str(), base_m, rec_m, rec_m - base_m)
        })
        .filter(|(_, _, _, delta)| *delta > 0.0)
        .collect();
    growth.sort_by(|a, b| b.3.total_cmp(&a.3).then_with(|| a.0.cmp(b.0)));
    if growth.is_empty() {
        body.push_str("- none recorded\n");
    } else {
        for (family, base_m, rec_m, delta) in growth.into_iter().take(TOP_FAMILIES) {
            let _ = writeln!(
                body,
                "- `{family}`: {base_m:.1}m -> {rec_m:.1}m (+{delta:.1}m)"
            );
        }
    }
}

fn write_slowest(body: &mut String, recent: &[&LandingSample]) {
    body.push_str("\nSlowest landings in the last 2 hours:\n");
    let mut slowest: Vec<&LandingSample> = recent.to_vec();
    slowest.sort_by(|a, b| {
        b.minutes
            .total_cmp(&a.minutes)
            .then_with(|| a.ticket.cmp(&b.ticket))
    });
    for sample in slowest.into_iter().take(TOP_SLOWEST) {
        let kind = if sample.is_cloud { "cloud" } else { "fleet" };
        let _ = writeln!(
            body,
            "- {}: {:.1}m ({kind}, {}, landed {})",
            sample.ticket,
            sample.minutes,
            sample.machine,
            pacific_text(sample.landed_at),
        );
    }
}

fn write_commits(
    body: &mut String,
    commits: &[IgniteCommit],
    commits_since: Timestamp,
    rise_start: Timestamp,
    rise_text: &str,
) {
    let _ = writeln!(
        body,
        "\nCommits touching `ignite/`, `ignite.toml` or `ignite/checks/` in the 3 hours before {rise_text}:"
    );
    if commits.is_empty() {
        let _ = writeln!(
            body,
            "None recorded in the hub for that window. List them with:\n\
             `git log --oneline --since='{commits_since}' --until='{rise_start}' \
             origin/staging -- ignite/ ignite.toml ignite/checks/`"
        );
    } else {
        for item in commits {
            let shas: Vec<&str> = item.commits.iter().map(|c| &c[..c.len().min(8)]).collect();
            let _ = writeln!(
                body,
                "- {} ({}): {}",
                item.ticket,
                pacific_text(item.landed_at),
                shas.join(", "),
            );
        }
    }
}

fn format_group(samples: &[&LandingSample]) -> String {
    match median_of(samples) {
        Some(med) => format!("{med:.1}m ({} landings)", samples.len()),
        None => "none (0 landings)".to_owned(),
    }
}

#[cfg(test)]
#[path = "slow_landings_tests.rs"]
mod tests;
