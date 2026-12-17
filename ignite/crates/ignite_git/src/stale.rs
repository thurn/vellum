//! Whether a landing puts files back the way they were before recently landed commits, without
//! saying so.
//!
//! A session's working files can fall behind its branch: some command moves the branch to a
//! newer tip and leaves the files as they were, as `git reset <tip>` does. The next commit then
//! records the older files, which silently undoes every commit landed in between, together
//! with the tests that guarded them, so the gate passes. One such landing, titled as adding
//! autoplay seeds, undid five fixes from five other tickets, and their bug reports stayed
//! closed while the bugs were back.
//!
//! The mark is exact: a changed file whose new content is byte for byte its content just
//! before a recent commit changed it. Ordinary edits almost never recreate an old file, and a
//! stale copy always does. Over 3,000 landings in nine days, besides reverts and re-landings
//! of reverted work, which are exempt, ten landings put two or more files back on purpose,
//! each undoing part of a recent commit. So the landing names the commits it would undo and
//! asks for an `Undoes: <commit>` line rather than refusing outright.

use std::collections::BTreeMap;
use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::traits::{Result, Undone};

use crate::cmd;

/// How many first-parent commits before the landing's base are searched.
pub const WINDOW: usize = 40;

/// What a landing from `base` to `head` puts back without acknowledging it: each changed file
/// whose content at `head` is its content just before one of the last [`WINDOW`] first-parent
/// commits up to `base` changed it, and differs from its content at `base`. A deleted file
/// counts when that commit created it.
///
/// Nothing is reported for a landing with a commit that is a revert. A file is not reported
/// when the commit it goes back past is itself a revert (the landing applies reverted work
/// again), or when a message in the landing names that commit after `This reverts commit ` or
/// `Undoes: `.
pub fn undone(repo: &Path, base: &Commit, head: &Commit) -> Result<Vec<Undone>> {
    let range = format!("{base}..{head}");
    let landing = cmd::run(repo, ["log", "--format=%B%x00", &range])?;
    // A landing that says it reverts something means to put files back.
    if landing
        .split('\0')
        .any(|message| is_revert(message.trim().lines().next().unwrap_or(""), message))
    {
        return Ok(Vec::new());
    }
    let changed = raw(&cmd::run(
        repo,
        [
            "diff",
            "--raw",
            "--no-renames",
            "--no-abbrev",
            base.as_str(),
            head.as_str(),
        ],
    )?);
    if changed.is_empty() {
        return Ok(Vec::new());
    }
    let history = cmd::run(
        repo,
        [
            "log",
            "--first-parent",
            "--no-merges",
            "--raw",
            "--no-renames",
            "--no-abbrev",
            &format!("--max-count={WINDOW}"),
            "--format=%x00%H%x00%s%x00%B%x00",
            base.as_str(),
        ],
    )?;
    let mut found: BTreeMap<String, Undone> = BTreeMap::new();
    // Newest first, so a file that went back past several commits names the oldest of them.
    for logged in commits(&history) {
        if is_revert(&logged.subject, &logged.body) || acknowledged(&landing, &logged.id) {
            continue;
        }
        for (path, before, _) in logged.files {
            let Some((at_base, at_head)) = changed.get(&path) else {
                continue;
            };
            if *at_head == before && *at_base != before {
                found.insert(
                    path.clone(),
                    Undone {
                        path,
                        commit: Commit::new(&logged.id)
                            .map_err(|e| ignite_core::traits::Error::Io(format!("git log: {e}")))?,
                        subject: logged.subject.clone(),
                    },
                );
            }
        }
    }
    Ok(found.into_values().collect())
}

/// The `--raw` lines of `text` as path to (old blob, new blob).
fn raw(text: &str) -> BTreeMap<String, (String, String)> {
    text.lines()
        .filter_map(raw_line)
        .map(|(p, o, n)| (p, (o, n)))
        .collect()
}

/// One `--raw` line, `:<mode> <mode> <old> <new> <status>\t<path>`, as (path, old, new).
fn raw_line(line: &str) -> Option<(String, String, String)> {
    let (meta, path) = line.strip_prefix(':')?.split_once('\t')?;
    let fields: Vec<&str> = meta.split_whitespace().collect();
    Some((
        path.to_owned(),
        (*fields.get(2)?).to_owned(),
        (*fields.get(3)?).to_owned(),
    ))
}

/// One commit of the history [`undone`] searches.
struct Logged {
    id: String,
    subject: String,
    body: String,
    /// Each file the commit changed, as (path, old blob, new blob).
    files: Vec<(String, String, String)>,
}

/// The commits of a `log` written with [`undone`]'s format.
fn commits(text: &str) -> Vec<Logged> {
    let fields: Vec<&str> = text.split('\0').collect();
    // The text starts with a separator, then four fields a commit: ID, subject, body, and the
    // raw lines git writes after the format (before the next commit's separator).
    fields
        .get(1..)
        .unwrap_or_default()
        .chunks(4)
        .filter_map(|chunk| {
            let [id, subject, body, rest] = chunk else {
                return None;
            };
            let files = rest.lines().filter_map(raw_line).collect();
            Some(Logged {
                id: id.trim().to_owned(),
                subject: (*subject).to_owned(),
                body: (*body).to_owned(),
                files,
            })
        })
        .collect()
}

/// Whether a commit undid another: `git revert` writes `This reverts commit`, and the
/// conventional subject is `revert:` or git's own `Revert "…"`.
fn is_revert(subject: &str, body: &str) -> bool {
    let lower = subject.to_ascii_lowercase();
    lower.starts_with("revert:")
        || lower.starts_with("revert \"")
        || body.contains("This reverts commit ")
}

/// Whether the landing's messages name `commit` after `This reverts commit ` or `Undoes: `.
fn acknowledged(messages: &str, commit: &str) -> bool {
    ["This reverts commit ", "Undoes: "].iter().any(|prefix| {
        messages.match_indices(prefix).any(|(at, _)| {
            messages[at + prefix.len()..]
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|word| !word.is_empty())
                // `git revert` ends the sentence with a full stop after the commit ID.
                .map(|word| word.trim_end_matches(['.', ';', ')']))
                .take_while(|word| word.chars().all(|c| c.is_ascii_hexdigit()))
                .any(|named| named.len() >= 7 && commit.starts_with(named))
        })
    })
}

#[cfg(test)]
#[path = "stale_tests.rs"]
mod tests;
