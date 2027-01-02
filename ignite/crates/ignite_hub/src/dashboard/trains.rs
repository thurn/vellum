//! The `trains` page: every release train the hub has kept, newest first, with what it carried,
//! how long it took and what went wrong, above a chart of how long recent trains spent in each
//! phase. Each train links to its own page ([`super::train`]). Below them, each check family's
//! oldest `master` verdict shows whether the checks trains defer still run within a day.
// Pages are built from many small fragments; building them with `format!` reads better than
// the allocation-free forms these lints suggest.
#![allow(clippy::format_collect, clippy::format_push_string)]

use rusqlite::Connection;

use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::train::{Phase, Record, VERDICT_BOUND_HOURS, VerdictAges};
use ignite_store::hub::train::timeline::{self, PhaseEntry, Summary};

use super::attention::frame;
use super::checks::charts::{self, Segment, number};
use super::checks::{legend, table};
use super::components::{self as c, PageOptions, Tone, esc};
use super::data::ReadError;
use super::spend_view::duration;

pub(crate) const PATH: &str = "trains";

/// How many of the newest trains the chart draws.
const CHARTED: usize = 30;

/// The phases in the order a train goes through them, with each one's label and colour.
pub(super) const PHASES: [(Phase, &str, &str); 6] = [
    (Phase::Preparing, "Preparing", "--tone-muted"),
    (Phase::Verifying, "Verifying", "--tone-blue"),
    (Phase::Repairing, "Repairing", "--tone-red"),
    (Phase::Promoting, "Promoting", "--tone-violet"),
    (Phase::Reconciling, "Reconciling", "--tone-amber"),
    (Phase::Complete, "Complete", "--tone-green"),
];

pub(super) fn phase_label(phase: Phase) -> &'static str {
    PHASES
        .iter()
        .find(|(known, ..)| *known == phase)
        .map_or("", |(_, label, _)| label)
}

pub(super) fn phase_colour(phase: Phase) -> &'static str {
    PHASES
        .iter()
        .find(|(known, ..)| *known == phase)
        .map_or("--tone-muted", |(.., colour)| colour)
}

/// The tone of a phase's dot.
pub(super) fn tone_of(phase: Phase) -> Tone {
    match phase {
        Phase::Preparing => Tone::Muted,
        Phase::Verifying => Tone::Blue,
        Phase::Repairing => Tone::Red,
        Phase::Promoting => Tone::Violet,
        Phase::Reconciling => Tone::Amber,
        Phase::Complete => Tone::Green,
    }
}

/// The address of train `id`'s page.
pub(super) fn train_url(root: &str, id: u64) -> String {
    format!("{root}{PATH}/{id}")
}

/// `time` in Pacific time, as `Tue Dec 15 7:24 AM`, with the exact time on hover. It is not a
/// `<time>` element, which the page's script would rewrite as an age: debugging a train needs
/// the clock time.
pub(super) fn pacific(time: Timestamp) -> String {
    let stamp = esc(&time.to_string());
    format!(
        "<span class=\"c-tip-target\" tabindex=\"0\" data-tip=\"{stamp}\">{}</span>",
        esc(&local_text(time, pacific_offset_minutes(time)))
    )
}

/// A count with thousands separated: `7`, `1,439`.
pub(super) fn count(value: u64) -> String {
    if value < 10 {
        value.to_string()
    } else {
        number(value as f64)
    }
}

/// The first seven characters of a commit, in monospace.
pub(super) fn short(commit: &str) -> String {
    c::mono(&commit.chars().take(7).collect::<String>())
}

/// What a train's state is called, and its tone: "Shipped" once it is complete, "Blocked"
/// while something stops it, and its phase otherwise.
pub(super) fn outcome(record: &Record) -> (&'static str, Tone) {
    match record.phase {
        Phase::Complete if record.retired => ("Retired", Tone::Muted),
        Phase::Complete => ("Shipped", Tone::Green),
        _ if record.blocked.is_some() => ("Blocked", Tone::Orange),
        Phase::Repairing => ("Repairing", Tone::Red),
        phase => (phase_label(phase), Tone::Blue),
    }
}

/// How long the train spent in each phase, in seconds, in [`PHASES`] order. The last phase runs
/// until `now` unless the train is complete.
pub(super) fn phase_seconds(phases: &[PhaseEntry], now: Timestamp) -> [f64; 6] {
    let mut seconds = [0.0; 6];
    for (i, entry) in phases.iter().enumerate() {
        if entry.phase == Phase::Complete {
            continue;
        }
        let end = phases.get(i + 1).map_or(now, |next| next.at);
        if let Some(slot) = PHASES.iter().position(|(phase, ..)| *phase == entry.phase) {
            seconds[slot] += end.seconds_since(entry.at).max(0.0);
        }
    }
    seconds
}

/// From the start of the train to its end, or to `now` while it runs.
pub(super) fn total_seconds(summary: &Summary, now: Timestamp) -> f64 {
    summary
        .completed_at
        .unwrap_or(now)
        .seconds_since(summary.record.started_at)
        .max(0.0)
}

/// A table that stays open, with HTML cells. The first row of `head` names the columns; a
/// column named in `numeric` is right-aligned.
pub(super) fn open_table(head: &[&str], numeric: &[usize], rows: &[Vec<String>]) -> String {
    let class = |column: usize| {
        if numeric.contains(&column) {
            " class=\"c-num\""
        } else {
            ""
        }
    };
    let header: String = head
        .iter()
        .enumerate()
        .map(|(i, name)| format!("<th{}>{}</th>", class(i), esc(name)))
        .collect();
    let body: String = rows
        .iter()
        .map(|row| {
            let cells: String = row
                .iter()
                .enumerate()
                .map(|(i, cell)| format!("<td{}>{cell}</td>", class(i)))
                .collect();
            format!("<tr>{cells}</tr>")
        })
        .collect();
    format!(
        "<div class=\"c-table\"><table class=\"c-checks-table\"><thead><tr>{header}</tr></thead>\
         <tbody>{body}</tbody></table></div>"
    )
}

/// The chart of the newest trains' time in each phase, oldest on the left, with its table.
fn chart(summaries: &[Summary], now: Timestamp) -> String {
    let shown: Vec<&Summary> = summaries.iter().take(CHARTED).rev().collect();
    let columns: Vec<(String, Vec<Segment>)> = shown
        .iter()
        .map(|summary| {
            let id = summary.record.pin.train.0;
            let seconds = phase_seconds(&summary.phases, now);
            let segments = PHASES
                .iter()
                .zip(seconds)
                .filter(|(_, s)| *s > 0.0)
                .map(|((_, label, colour), s)| {
                    (
                        s / 3600.0,
                        *colour,
                        format!("Train {id}: {} {label}", duration(s)),
                    )
                })
                .collect();
            (id.to_string(), segments)
        })
        .collect();
    let rows: Vec<Vec<String>> = shown
        .iter()
        .map(|summary| {
            let seconds = phase_seconds(&summary.phases, now);
            let mut row = vec![summary.record.pin.train.0.to_string()];
            row.extend(seconds[..5].iter().map(|s| number(s / 3600.0)));
            row.push(number(total_seconds(summary, now) / 3600.0));
            row
        })
        .collect();
    let mut head = vec!["Train"];
    head.extend(PHASES[..5].iter().map(|(_, label, _)| *label));
    head.push("Total");
    let keys: Vec<(&str, &str)> = PHASES[..5]
        .iter()
        .map(|(_, label, colour)| (*label, *colour))
        .collect();
    let inferred = if shown.iter().any(|s| s.phases.iter().any(|p| p.inferred)) {
        "<p class=\"c-muted\">Trains that ran before the hub logged phases show the times read \
         from their Git journal, which have no repairing phase.</p>"
            .to_owned()
    } else {
        String::new()
    };
    super::checks::card(
        "Hours in each phase",
        "From the cut to the end of reconciliation, for each of the newest trains.",
        &(charts::columns(&columns, 0.0)
            + &legend(&keys)
            + &inferred
            + &table(&head.iter().map(|h| &**h).collect::<Vec<_>>(), &rows)),
    )
}

fn list(root: &str, summaries: &[Summary], now: Timestamp) -> String {
    let rows: Vec<Vec<String>> = summaries
        .iter()
        .map(|summary| {
            let record = &summary.record;
            let id = record.pin.train.0;
            let (label, tone) = outcome(record);
            let mut state = c::dot(tone, label, record.blocked.as_deref());
            for owed in record.owed.iter().filter(|owed| owed.is_open()) {
                state.push(' ');
                state.push_str(&c::muted(&esc(&format!("owes {}", owed.ticket))));
            }
            let took = match summary.shipped_at {
                Some(shipped) => duration(shipped.seconds_since(record.started_at)),
                None if record.phase == Phase::Complete => "–".to_owned(),
                None => format!("{} so far", duration(now.seconds_since(record.started_at))),
            };
            vec![
                c::link(&train_url(root, id), &format!("Train {id}"), None, ""),
                state,
                pacific(record.cutoff),
                esc(&took),
                summary.groups.to_string(),
                summary.tickets.to_string(),
                record.pin.generation.to_string(),
                summary.failed_checks.to_string(),
                summary.repairs.to_string(),
                summary.deferred.to_string(),
            ]
        })
        .collect();
    open_table(
        &[
            "Train",
            "State",
            "Cut at",
            "Time to ship",
            "Landings",
            "Tickets",
            "Generations",
            "Failed checks",
            "Repairs",
            "Deferred",
        ],
        &[4, 5, 6, 7, 8, 9],
        &rows,
    )
}

/// Each family's oldest `master` verdict as upkeep last measured it, the oldest first, with any
/// family past the 24-hour bound marked.
fn verdict_ages(ages: &VerdictAges) -> String {
    let rows: Vec<Vec<String>> = ages
        .families
        .iter()
        .map(|age| {
            let seconds = ages.measured_at.seconds_since(age.newest);
            let (tone, label) = if seconds / 3600.0 > VERDICT_BOUND_HOURS {
                (Tone::Red, "Over a day")
            } else {
                (Tone::Green, "Within a day")
            };
            vec![
                esc(&age.family),
                c::dot(tone, label, None),
                esc(age.check.as_str()),
                pacific(age.newest),
                esc(&duration(seconds)),
                age.checks.to_string(),
            ]
        })
        .collect();
    super::checks::card(
        "Oldest master verdict by family",
        &format!(
            "For each family, the check with the oldest verdict among those the last shipped \
             train listed: a result at the key it listed counts from the promotion. Checks a \
             train defers run on master after it ships, so none should wait over a day. \
             Measured {}.",
            local_text(ages.measured_at, pacific_offset_minutes(ages.measured_at))
        ),
        &open_table(
            &["Family", "State", "Check", "Verdict", "Age", "Checks"],
            &[5],
            &rows,
        ),
    )
}

/// The `trains` page.
pub(crate) fn options(
    conn: &Connection,
    root: &str,
    seq: &str,
    now: Timestamp,
) -> Result<PageOptions, ReadError> {
    let summaries = timeline::summaries(conn)?;
    let body = if summaries.is_empty() {
        c::empty("No release train has been cut yet.")
    } else {
        c::section("Time to ship", &chart(&summaries, now), None, None, 3)
            + &c::section(
                "Trains",
                &list(root, &summaries, now),
                Some(summaries.len()),
                None,
                3,
            )
    };
    let body = match ignite_store::hub::verdict_ages::stored(conn)? {
        Some(ages) if !ages.families.is_empty() => {
            body + &c::section("Deferred checks", &verdict_ages(&ages), None, None, 3)
        }
        _ => body,
    };
    Ok(frame(
        root,
        seq,
        PATH,
        "Each release train: what it carried, how long it took to ship and what failed.",
        &body,
    ))
}
