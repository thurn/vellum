//! Maintenance rounds: a ticket labeled [`MAINTENANCE_LABEL`] that does one round of a
//! repository-wide playbook, the meta-ticket of the same label whose body says how to do a round
//! and whose notes carry what rounds leave for each other.
//!
//! A round needs three things a cloud session's token does not otherwise reach: the active
//! tickets and recent bug reports that the playbook tells it to review, and a way to write its
//! findings into the playbook's notes. Two hub routes give it them (`ignite ticket maintenance
//! context` and `apply`), on the private listener and on the cloud listener alike:
//!
//! - the context route answers a bounded [`MaintenanceContext`], and records on the round's
//!   metadata the theme it takes ([`THEME_META`]) and the parts of the notes it read
//!   ([`BASE_META`]);
//! - the apply route reads the round's own notes as a [`RoundResult`] and merges it into the
//!   playbook's notes with [`merge`], which changes only the round's theme, the review cursors
//!   and the list of recent rounds, so rounds that run at the same time keep each other's work.
//!
//! The playbook's notes are lines of text that people and agents also read. [`merge`] reads them
//! in this shape, and leaves every other line as it was:
//!
//! ```text
//! Next theme: 2. Architecture and modularity
//! bugs.md reviewed through: d65216a
//! Bug reports reviewed through: 2026-12-19T14:21:07Z
//!
//! Recent rounds:
//! - Theme 1: what the round changed, and its commit.
//!
//! Candidates:
//! 1. Type safety and correctness:
//! - a candidate, with its files and evidence
//! 2. Architecture and modularity:
//! - ...
//! ```
//!
//! A round's own notes, which it writes with `ignite ticket update <round> --notes-file`, have
//! a `Round:` line, any `... reviewed through:` lines it advanced, and its theme's candidates:
//!
//! ```text
//! Round: what changed, and its commit.
//! bugs.md reviewed through: 1a2b3c4
//! Candidates:
//! - the most valuable candidate left
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::{Seq, TicketId};
use crate::protocol::tickets::{MAINTENANCE_LABEL, Status};
use crate::time::Timestamp;

/// The round's metadata key for the number of the theme it takes. A filer may set it; otherwise
/// the first context read sets it from the playbook's `Next theme:` line.
pub const THEME_META: &str = "maintenance_theme";

/// The round's metadata key for the [`Base`] its last context read recorded.
pub const BASE_META: &str = "maintenance_base";

/// The round's metadata key that names its playbook, for a round that is neither under it nor
/// able to find it as the only open meta-ticket labeled [`MAINTENANCE_LABEL`].
pub const PLAYBOOK_META: &str = "maintenance_playbook";

/// The label of the bug reports a round reviews.
pub const BUG_REPORT_LABEL: &str = "bug-report";

/// How far back a round reviews bug reports when the notes record no cursor time.
pub const DEFAULT_REVIEW_DAYS: f64 = 14.0;

/// The most recent rounds the notes keep.
pub const RECENT_ROUNDS: usize = 8;

/// The most candidates the notes keep for one theme.
pub const MAX_CANDIDATES: usize = 5;

const NEXT_THEME: &str = "Next theme:";
const RECENT: &str = "Recent rounds:";
const CANDIDATES: &str = "Candidates:";
const ROUND: &str = "Round:";
const CURSOR: &str = " reviewed through:";
const REPORT_CURSOR: &str = "Bug reports reviewed through:";

/// What a round reads before it starts: the playbook, its theme, the active tickets and the bug
/// reports since the notes' cursor. Ticket metadata and attachments are left out, since bug
/// reports carry the reporter's private details there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceContext {
    pub round: TicketId,
    pub theme: u32,
    pub playbook: Playbook,
    pub active: Vec<ActiveWork>,
    pub bug_reports_since: Timestamp,
    pub bug_reports: Vec<BugReport>,
    /// Whether a list or a text was cut to stay within the snapshot's bounds.
    pub truncated: bool,
}

/// The playbook meta-ticket's text, which a round reads and never changes but through [`merge`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Playbook {
    pub id: TicketId,
    pub title: String,
    pub body: String,
    pub notes: String,
    pub version: Seq,
}

/// A ticket in progress and the paths its text names, which a round avoids editing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveWork {
    pub id: TicketId,
    pub title: String,
    pub paths: Vec<String>,
}

/// A bug report filed or closed since the notes' cursor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BugReport {
    pub id: TicketId,
    pub title: String,
    pub status: Status,
    pub created_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    pub close_reason: Option<String>,
    pub body: String,
}

/// The body of an apply: the round whose notes to merge. A cloud session may name only its own
/// ticket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaintenanceApply {
    pub round: TicketId,
}

/// The answer to an apply.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaintenanceApplied {
    pub playbook: TicketId,
    pub version: Seq,
    pub theme: u32,
    /// The theme the notes now name next, when this round moved it on.
    pub next_theme: Option<u32>,
    /// The cursors left as they were because another round changed them after this one read.
    pub kept_cursors: Vec<String>,
}

/// The parts of the playbook's notes a round read, recorded by its last context read, against
/// which [`merge`] tells its own changes from another round's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Base {
    pub version: Seq,
    /// The theme's candidate lines.
    pub candidates: Vec<String>,
    /// Each cursor line, by its key (the text before `reviewed through:`).
    pub cursors: BTreeMap<String, String>,
}

impl Base {
    /// The parts of `notes`, at `version`, that a round of `theme` may change.
    pub fn read(notes: &str, version: Seq, theme: u32) -> Self {
        let lines = lines(notes);
        Self {
            version,
            candidates: theme_block(&lines, theme)
                .map(|(start, end)| lines[start..end].to_vec())
                .unwrap_or_default(),
            cursors: cursors(&lines),
        }
    }
}

/// What a round found, from its own notes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundResult {
    /// The round's line for the recent rounds, without the theme.
    pub round: String,
    /// Each cursor line the round advanced, by its key.
    pub cursors: BTreeMap<String, String>,
    /// The theme's candidate lines, at most [`MAX_CANDIDATES`] items.
    pub candidates: Vec<String>,
}

impl RoundResult {
    /// The result in a round's `notes`, or why there is none.
    pub fn parse(notes: &str) -> Result<Self, String> {
        let lines = lines(notes);
        let round = lines
            .iter()
            .find_map(|line| line.trim().strip_prefix(ROUND))
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
            .ok_or_else(|| {
                "the round's notes have no `Round:` line saying what it changed".to_owned()
            })?;
        let candidates = lines
            .iter()
            .position(|line| line.trim() == CANDIDATES)
            .map(|start| capped(&lines[start + 1..]))
            .unwrap_or_default();
        Ok(Self {
            round,
            cursors: cursors(&lines),
            candidates,
        })
    }
}

/// Why [`merge`] did not apply a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeError {
    /// The notes have no candidates heading for the theme.
    NoTheme(u32),
    /// Another round changed the theme's candidates after this one read them.
    ThemeChanged(u32),
}

impl std::fmt::Display for MergeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoTheme(theme) => write!(
                f,
                "the playbook's notes have no `{theme}. <name>:` heading under `{CANDIDATES}`"
            ),
            Self::ThemeChanged(theme) => write!(
                f,
                "another round changed theme {theme}'s candidates after this round read them: \
                 read the context again, merge its candidates into this round's notes and apply \
                 again"
            ),
        }
    }
}

/// The playbook's notes after a round merged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merged {
    pub notes: String,
    pub next_theme: Option<u32>,
    pub kept_cursors: Vec<String>,
}

/// `current`, the playbook's notes now, with the result of a round of `theme` that read `base`:
///
/// - the theme's candidates become the result's, unless another round changed them after
///   `base`, which is a [`MergeError::ThemeChanged`];
/// - each cursor the result names takes the result's line, unless another round changed it after
///   `base`, when the later of the two bug report times is kept, and any other cursor is kept;
/// - the round's line goes first in the recent rounds, which keep [`RECENT_ROUNDS`];
/// - `Next theme:` moves to the theme after this one when it named this one, and otherwise
///   stays, since a round that ran beside this one already moved it.
///
/// Every other line, other themes' candidates included, is kept as it is.
pub fn merge(
    current: &str,
    base: &Base,
    theme: u32,
    result: &RoundResult,
) -> Result<Merged, MergeError> {
    let mut lines = lines(current);
    let (start, end) = theme_block(&lines, theme).ok_or(MergeError::NoTheme(theme))?;
    if lines[start..end] != base.candidates[..] {
        return Err(MergeError::ThemeChanged(theme));
    }
    lines.splice(start..end, result.candidates.iter().cloned());

    let mut kept_cursors = Vec::new();
    let now = cursors(&lines);
    for (key, line) in &result.cursors {
        let current_line = now.get(key);
        let changed = current_line.is_some() && current_line != base.cursors.get(key);
        let chosen = match current_line {
            Some(current_line) if changed => {
                kept_cursors.push(key.clone());
                later_report_cursor(key, current_line, line)
            }
            _ => line.clone(),
        };
        match lines
            .iter()
            .position(|l| cursor_key(l).as_ref() == Some(key))
        {
            Some(index) => lines[index] = chosen,
            None => lines.insert(header_end(&lines), chosen),
        }
    }

    add_recent(&mut lines, format!("- Theme {theme}: {}", result.round));

    let themes = themes(&lines);
    let mut next_theme = None;
    if let Some(index) = lines.iter().position(|l| l.trim().starts_with(NEXT_THEME))
        && leading_number(lines[index].trim()[NEXT_THEME.len()..].trim()) == Some(theme)
        && let Some((next, name)) = themes
            .iter()
            .find(|(number, _)| *number > theme)
            .or_else(|| themes.first())
    {
        lines[index] = format!("{NEXT_THEME} {next}. {name}");
        next_theme = Some(*next);
    }
    let mut notes = lines.join("\n");
    notes.push('\n');
    Ok(Merged {
        notes,
        next_theme,
        kept_cursors,
    })
}

/// The theme the notes' `Next theme:` line names.
pub fn next_theme(notes: &str) -> Option<u32> {
    notes.lines().find_map(|line| {
        let rest = line.trim().strip_prefix(NEXT_THEME)?;
        leading_number(rest.trim())
    })
}

/// The time the notes' bug report cursor names, as its first word.
pub fn report_cursor(notes: &str) -> Option<Timestamp> {
    notes.lines().find_map(|line| {
        let rest = line.trim().strip_prefix(REPORT_CURSOR)?;
        rest.split_whitespace().next()?.parse().ok()
    })
}

/// Whether `labels` make a ticket a maintenance round or its playbook.
pub fn is_maintenance(labels: &[String]) -> bool {
    labels.iter().any(|label| label == MAINTENANCE_LABEL)
}

fn lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text
        .lines()
        .map(|line| line.trim_end().to_owned())
        .collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

fn leading_number(text: &str) -> Option<u32> {
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The key of a cursor line, such as `bugs.md` for `bugs.md reviewed through: d65216a`. A list
/// item is never a cursor.
fn cursor_key(line: &str) -> Option<String> {
    let line = line.trim();
    if line.starts_with('-') {
        return None;
    }
    line.find(CURSOR).map(|at| line[..at].to_owned())
}

fn cursors(lines: &[String]) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for line in lines {
        if let Some(key) = cursor_key(line) {
            found.entry(key).or_insert_with(|| line.trim().to_owned());
        }
    }
    found
}

/// For the bug report cursor, whichever of the two lines names the later time; for any other,
/// `current`, the other round's.
fn later_report_cursor(key: &str, current: &str, ours: &str) -> String {
    if format!("{key}{CURSOR}") == REPORT_CURSOR
        && let (Some(theirs_at), Some(ours_at)) = (report_cursor(current), report_cursor(ours))
        && ours_at > theirs_at
    {
        return ours.to_owned();
    }
    current.to_owned()
}

/// The index just past the header lines (`Next theme:` and the cursors), where a new cursor goes.
fn header_end(lines: &[String]) -> usize {
    lines
        .iter()
        .rposition(|line| line.trim().starts_with(NEXT_THEME) || cursor_key(line).is_some())
        .map_or(0, |index| index + 1)
}

/// A candidates heading, such as `1. Type safety and correctness:`, as its number and name.
fn heading(line: &str) -> Option<(u32, String)> {
    let line = line.trim();
    let name = line.strip_suffix(':')?;
    let number = leading_number(name)?;
    let name = name[number.to_string().len()..].strip_prefix(". ")?;
    Some((number, name.trim().to_owned()))
}

fn candidates_start(lines: &[String]) -> Option<usize> {
    lines.iter().position(|line| line.trim() == CANDIDATES)
}

/// Every theme under `Candidates:`, by number.
fn themes(lines: &[String]) -> Vec<(u32, String)> {
    let Some(start) = candidates_start(lines) else {
        return Vec::new();
    };
    let mut themes: Vec<(u32, String)> = lines[start + 1..]
        .iter()
        .filter_map(|line| heading(line))
        .collect();
    themes.sort();
    themes.dedup_by_key(|(number, _)| *number);
    themes
}

/// The lines of `theme`'s candidates, after its heading up to the next heading or the end, with
/// trailing blank lines left out.
fn theme_block(lines: &[String], theme: u32) -> Option<(usize, usize)> {
    let start = candidates_start(lines)?;
    let heading_at = (start + 1..lines.len())
        .find(|&index| heading(&lines[index]).is_some_and(|(number, _)| number == theme))?;
    let mut end = (heading_at + 1..lines.len())
        .find(|&index| heading(&lines[index]).is_some())
        .unwrap_or(lines.len());
    while end > heading_at + 1 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    Some((heading_at + 1, end))
}

/// The first [`MAX_CANDIDATES`] items of `lines`, each a `- ` line and the indented lines after
/// it, up to a blank line.
fn capped(lines: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    let mut items = 0;
    for line in lines {
        if line.trim().is_empty() {
            break;
        }
        if line.trim_start().starts_with('-') && !line.starts_with(char::is_whitespace) {
            items += 1;
        }
        if items > MAX_CANDIDATES {
            break;
        }
        if items > 0 {
            kept.push(line.clone());
        }
    }
    kept
}

/// Puts `entry` first under `Recent rounds:`, which it adds before the candidates when the notes
/// have none, and keeps [`RECENT_ROUNDS`] items.
fn add_recent(lines: &mut Vec<String>, entry: String) {
    let found = lines.iter().position(|line| line.trim() == RECENT);
    let start = found.unwrap_or_else(|| {
        let at = candidates_start(lines).unwrap_or(lines.len());
        lines.splice(at..at, [RECENT.to_owned(), String::new()]);
        at
    });
    lines.insert(start + 1, entry);
    let mut items = 0;
    let mut index = start + 1;
    while index < lines.len() {
        let line = &lines[index];
        if line.trim().is_empty() || line.trim() == CANDIDATES {
            break;
        }
        if line.starts_with('-') {
            items += 1;
        }
        if items > RECENT_ROUNDS {
            lines.remove(index);
        } else {
            index += 1;
        }
    }
}

#[cfg(test)]
#[path = "maintenance_tests.rs"]
mod tests;
