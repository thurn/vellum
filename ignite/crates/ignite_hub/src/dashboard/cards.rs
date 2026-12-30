//! The `cards` page: how many cards are implemented, and a chart of that number over the last
//! 6 hours, 24 hours, 7 days or 30 days, which the `range` parameter picks. The numbers come
//! from git ([`crate::card_counts`]), and the goal beside them from a command
//! ([`crate::card_goal`]). Below them are the sets that are complete at each bar of
//! `[cards.sets]`, read from the tickets. Times are Pacific, like the reports'.
// Pages are built from many small fragments; building them with `format!` reads better than
// the allocation-free forms these lints suggest.
#![allow(clippy::format_collect, clippy::format_push_string)]

use rusqlite::{Connection, params};

use ignite_core::cards::{Bar, Sets};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};

use super::attention::frame;
use super::components::{self as c, PageOptions, esc};
use super::data::ReadError;
use super::references::ticket_url;
use crate::card_counts::{CardFiles, History};
use crate::card_goal::CardGoal;

/// The page's path after the dashboard root.
pub(crate) const PATH: &str = "cards";

/// A span of time the chart can cover, ending now.
struct Range {
    /// The `range` parameter's value.
    key: &'static str,
    label: &'static str,
    /// The seconds between two points of the line.
    step_s: u32,
    /// How many steps the range has: a multiple of [`X_LABELS`] and of `row_steps`.
    steps: u32,
    /// How many steps one row of the table covers.
    row_steps: u32,
    /// Whether the axis names times of day rather than dates.
    hours: bool,
}

const RANGES: [Range; 4] = [
    Range {
        key: "6h",
        label: "6 hours",
        step_s: 300,
        steps: 72,
        row_steps: 12,
        hours: true,
    },
    Range {
        key: "24h",
        label: "24 hours",
        step_s: 900,
        steps: 96,
        row_steps: 8,
        hours: true,
    },
    Range {
        key: "7d",
        label: "7 days",
        step_s: 7_200,
        steps: 84,
        row_steps: 12,
        hours: false,
    },
    Range {
        key: "30d",
        label: "30 days",
        step_s: 21_600,
        steps: 120,
        row_steps: 4,
        hours: false,
    },
];

/// The range a page shows when the address names no other: 7 days.
const DEFAULT: usize = 2;

/// How many intervals the time axis's labels divide it into.
const X_LABELS: u32 = 4;

/// One point of the line.
struct Point {
    at: Timestamp,
    cards: i64,
}

/// The page at `/cards` for the range named `range`. `files` is `None` on a hub with no
/// checkout, or when `ignite.toml` names no card files.
pub(crate) fn options(
    conn: &Connection,
    root: &str,
    seq: &str,
    files: Option<&CardFiles>,
    range: Option<&str>,
    now: Timestamp,
) -> Result<PageOptions, ReadError> {
    let Some(files) = files else {
        let body = c::empty("No card files are configured in ignite.toml.");
        return Ok(frame(root, seq, PATH, "", &body));
    };
    let body = match files.history(now) {
        Ok(history) => {
            let range = RANGES
                .iter()
                .find(|offered| Some(offered.key) == range)
                .unwrap_or(&RANGES[DEFAULT]);
            let missing = history.missing.as_ref().map_or_else(String::new, |error| {
                format!(
                    "<p class=\"c-eff-stale\">Cards without a file are missing from these \
                     numbers: {}</p>",
                    esc(error)
                )
            });
            missing + &content(root, &history, files.goal().map(AsRef::as_ref), range, now)
        }
        Err(error) => c::empty(&format!("The card files could not be read: {error}")),
    };
    let sets = files
        .sets()
        .map_or_else(|| Ok(String::new()), |sets| complete_sets(conn, root, sets))?;
    Ok(frame(root, seq, PATH, files.note(), &(body + &sets)))
}

/// A section for each bar of `sets` with the sets that have met it.
fn complete_sets(conn: &Connection, root: &str, sets: &Sets) -> Result<String, ReadError> {
    sets.bars
        .iter()
        .map(|bar| {
            let complete = sets_at(conn, &sets.label, bar)?;
            let list = if complete.is_empty() {
                c::empty("No sets yet.")
            } else {
                c::rows(complete.iter().map(|set| {
                    c::row(
                        &esc(&set.name),
                        &set.closed_at.map_or_else(String::new, |at| esc(&date(at))),
                        Some(&ticket_url(root, &set.epic)),
                    )
                }))
            };
            let note = format!("<p class=\"c-cards-bar\">{}</p>", esc(&bar.note));
            let count = Some(complete.len());
            Ok(c::section(&bar.heading, &(note + &list), count, None, 3))
        })
        .collect()
}

/// A set that has met a bar.
struct CompleteSet {
    epic: String,
    name: String,
    closed_at: Option<Timestamp>,
}

/// The sets whose epic for `bar` is closed, the most recently closed first.
fn sets_at(conn: &Connection, label: &str, bar: &Bar) -> Result<Vec<CompleteSet>, ReadError> {
    let mut statement = conn.prepare(
        "SELECT id, title, closed_at FROM tickets
         WHERE type = 'epic' AND status = 'closed'
           AND EXISTS (SELECT 1 FROM json_each(tickets.labels) WHERE value = ?1)
         ORDER BY closed_at DESC, id",
    )?;
    let closed = statement
        .query_map(params![label], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let ending = format!(", {}", bar.name);
    Ok(closed
        .into_iter()
        .filter_map(|(epic, title, closed_at)| {
            Some(CompleteSet {
                epic,
                name: title.strip_suffix(&ending)?.to_owned(),
                closed_at: closed_at.and_then(|at| Timestamp::parse(&at).ok()),
            })
        })
        .collect())
}

fn content(
    root: &str,
    history: &History,
    goal: Option<&CardGoal>,
    range: &Range,
    now: Timestamp,
) -> String {
    let points: Vec<Point> = (0..=range.steps)
        .map(|step| {
            let back = f64::from(range.step_s) * f64::from(range.steps - step);
            let at = now.plus_seconds(-back);
            Point {
                at,
                cards: history.at(at),
            }
        })
        .collect();
    let (of, progress) = goal.map_or_else(Default::default, |goal| goal_text(goal, history));
    let gained = history.total() - points[0].cards;
    format!(
        "<div class=\"c-cards-head\"><div class=\"c-eff-headline\">\
         <span class=\"c-eff-value\">{}</span>{of}\
         <span class=\"c-eff-change\">{} in the last {}</span></div>{}</div>{progress}{}{}",
        number(history.total()),
        signed(gained),
        range.label,
        control(root, range),
        chart(&points, range),
        table(&points, range),
    )
}

/// The goal beside the number of implemented cards, and the paragraph under them that says how
/// many cards are left and what the goal counts.
fn goal_text(goal: &CardGoal, history: &History) -> (String, String) {
    let known = goal.known();
    let error = known.error.map_or_else(String::new, |error| {
        format!(
            "<p class=\"c-eff-stale\">The goal could not be counted: {}</p>",
            esc(&error)
        )
    });
    let Some((at, counted)) = known.counted else {
        let waiting = "<p class=\"c-eff-change\">The goal is being counted.</p>";
        let text = if error.is_empty() {
            waiting.to_owned()
        } else {
            error
        };
        return (String::new(), text);
    };
    let left = (counted.count - (history.total() - counted.outside)).max(0);
    let outside = match counted.outside {
        0 => String::new(),
        1 => " 1 implemented card is outside the goal.".to_owned(),
        many => format!(" {} implemented cards are outside the goal.", number(many)),
    };
    let of = format!(
        "<span class=\"c-eff-change\">of {}</span>",
        number(counted.count)
    );
    let progress = format!(
        "<p class=\"c-eff-change\">{} left to implement.{outside} {} Counted {}.</p>{error}",
        number(left),
        esc(goal.note()),
        moment(at),
    );
    (of, progress)
}

/// The segmented control that switches the range.
fn control(root: &str, shown: &Range) -> String {
    let links: String = RANGES
        .iter()
        .map(|range| {
            let current = if range.key == shown.key {
                " aria-current=\"true\""
            } else {
                ""
            };
            format!(
                "<a href=\"{}{PATH}?range={}\"{current}>{}</a>",
                esc(root),
                range.key,
                range.label
            )
        })
        .collect();
    format!("<nav class=\"c-segmented c-checks-window\" aria-label=\"Range\">{links}</nav>")
}

/// The line of `points` over round gridlines, with a crosshair, a dot and a tooltip on whichever
/// point the pointer is nearest. The line stretches to the page's width; its labels are text in
/// the page, so they keep their size on a narrow screen.
fn chart(points: &[Point], range: &Range) -> String {
    let low = points.iter().map(|p| p.cards).min().unwrap_or(0);
    let high = points.iter().map(|p| p.cards).max().unwrap_or(0);
    let ticks = ticks(low, high);
    let (low, high) = (ticks[0], ticks[ticks.len() - 1]);
    let y = |cards: i64| 100.0 * float(high - cards) / float(high - low);
    let width = 100.0 / f64::from(range.steps);
    let placed: Vec<(f64, f64, &Point)> = (0..=range.steps)
        .zip(points)
        .map(|(step, p)| (width * f64::from(step), y(p.cards), p))
        .collect();
    let grid: String = ticks
        .iter()
        .map(|tick| {
            format!(
                "<line class=\"c-eff-grid\" x1=\"0\" x2=\"100\" y1=\"{0:.2}\" y2=\"{0:.2}\" \
                 vector-effect=\"non-scaling-stroke\"/>",
                y(*tick)
            )
        })
        .collect();
    let values: String = ticks
        .iter()
        .map(|tick| {
            format!(
                "<span style=\"top:{:.2}%\">{}</span>",
                y(*tick),
                number(*tick)
            )
        })
        .collect();
    let line: Vec<String> = placed
        .iter()
        .map(|(x, y, _)| format!("{x:.2},{y:.2}"))
        .collect();
    // The dot is a line of no length with a round cap, so that it stays round however far the
    // chart is stretched.
    let marks: String = placed
        .iter()
        .map(|(x, y, p)| {
            let left = (x - width / 2.0).max(0.0);
            let right = (x + width / 2.0).min(100.0);
            format!(
                "<g class=\"c-eff-point\" data-tip=\"{}: {} cards\">\
                 <rect class=\"c-cards-hit\" x=\"{left:.2}\" y=\"0\" width=\"{:.2}\" \
                 height=\"100\"/>\
                 <line class=\"c-cards-cross\" x1=\"{x:.2}\" x2=\"{x:.2}\" y1=\"0\" y2=\"100\" \
                 vector-effect=\"non-scaling-stroke\"/>\
                 <line class=\"c-eff-dot\" x1=\"{x:.2}\" x2=\"{x:.2}\" y1=\"{y:.2}\" \
                 y2=\"{y:.2}\" vector-effect=\"non-scaling-stroke\"/></g>",
                esc(&moment(p.at)),
                number(p.cards),
                right - left,
            )
        })
        .collect();
    let times: String = placed
        .iter()
        .step_by((range.steps / X_LABELS) as usize)
        .enumerate()
        .map(|(i, (x, _, p))| {
            let place = match i {
                0 => "first",
                4 => "last",
                _ => "mid",
            };
            let text = if range.hours { clock(p.at) } else { date(p.at) };
            format!("<span class=\"c-eff-{place}\" style=\"left:{x:.2}%\">{text}</span>")
        })
        .collect();
    format!(
        "<div class=\"c-eff-chart\" role=\"img\" \
         aria-label=\"Cards implemented over the last {}\">\
         <div class=\"c-eff-ylabels\">{values}</div><div class=\"c-eff-plot\">\
         <svg viewBox=\"0 0 100 100\" preserveAspectRatio=\"none\">{grid}\
         <polyline points=\"{}\" vector-effect=\"non-scaling-stroke\"/>{marks}</svg>\
         <div class=\"c-eff-xlabels\">{times}</div></div></div>",
        range.label,
        line.join(" ")
    )
}

/// The chart's numbers at wider steps, newest first, with the cards added in each.
fn table(points: &[Point], range: &Range) -> String {
    let every: Vec<&Point> = points.iter().step_by(range.row_steps as usize).collect();
    let rows: String = every
        .windows(2)
        .rev()
        .map(|pair| {
            format!(
                "<tr><td>{}</td><td class=\"c-num\">{}</td><td class=\"c-num\">{}</td></tr>",
                esc(&moment(pair[1].at)),
                number(pair[1].cards),
                signed(pair[1].cards - pair[0].cards)
            )
        })
        .collect();
    c::disclosure(
        "Table",
        &format!(
            "<table class=\"c-checks-table\"><thead><tr><th>Up to (Pacific)</th>\
             <th class=\"c-num\">Cards</th><th class=\"c-num\">Change</th></tr></thead>\
             <tbody>{rows}</tbody></table>"
        ),
        false,
    )
}

/// Whole gridline values around `low` to `high`, at steps of 1, 2 or 5 times a power of ten.
/// There are always at least two, so a number that did not change still has a scale.
fn ticks(low: i64, high: i64) -> Vec<i64> {
    let mut step = 1;
    for factor in [2, 5, 10].iter().cycle() {
        if step * 4 >= high - low {
            break;
        }
        let power = 10_i64.pow(step.ilog10());
        step = power * factor;
    }
    let first = low.div_euclid(step) * step;
    let mut found = vec![first, first + step];
    while found[found.len() - 1] < high {
        found.push(found[found.len() - 1] + step);
    }
    found
}

/// A count of cards as a coordinate. Counts stay far below what an `i32` holds.
fn float(cards: i64) -> f64 {
    f64::from(i32::try_from(cards).unwrap_or(i32::MAX))
}

/// A number with commas between its thousands: 6,741.
fn number(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    if value < 0 {
        format!("−{text}")
    } else {
        text
    }
}

/// A change with its sign: +2,071, −4 or 0.
fn signed(change: i64) -> String {
    if change > 0 {
        format!("+{}", number(change))
    } else {
        number(change)
    }
}

/// A Pacific date and time: "Wed Dec 23 3:15 PM".
fn moment(at: Timestamp) -> String {
    local_text(at, pacific_offset_minutes(at))
}

/// The date of [`moment`]: "Dec 23".
fn date(at: Timestamp) -> String {
    let text = moment(at);
    let words: Vec<&str> = text.split(' ').collect();
    words[1..3].join(" ")
}

/// The time of [`moment`]: "3:15 PM".
fn clock(at: Timestamp) -> String {
    let text = moment(at);
    let words: Vec<&str> = text.split(' ').collect();
    words[3..].join(" ")
}

#[cfg(test)]
mod tests {
    use super::ticks;

    #[test]
    fn gridlines_are_whole_numbers_that_enclose_the_values() {
        assert_eq!(ticks(6741, 6741), [6741, 6742]);
        assert_eq!(ticks(10, 13), [10, 11, 12, 13]);
        assert_eq!(ticks(167, 6741), [0, 2000, 4000, 6000, 8000]);
        assert_eq!(ticks(6412, 6741), [6400, 6500, 6600, 6700, 6800]);
    }
}
