//! The text of `ignite start`, `ignite brief`, `ignite release` and `ignite close`.
//!
//! Each line is a label padded to one column and a value, the verdict first, as every verb
//! prints:
//!
//! ```text
//! ticket   Tq44s.9.48  Manual table: counter names, untap lock
//! tree     /trees/tree-07  at staging 8c1f2ab
//! title    ⚒️ [Tq44s.9.48] Manual table: counter names, untap lock
//! files    crates/scene/src/table/badges.rs
//! needs    Tq44s.9.31 landed 2f0c1d9: "badges draw from one record pool"
//! next     set the title first, then cd to the tree, read the files and edit
//! ```

use std::fmt::Write as _;
use std::path::Path;

use serde_json::{Value, json};

use ignite_core::ids::{Commit, Handle, TicketId, TreeId};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{DependencyNote, TicketBrief};
use ignite_core::protocol::reverted::Mark;
use ignite_core::protocol::tickets::{EpicDesign, Ticket};
use ignite_core::traits::Error;

use super::{Resumed, Saved};

/// The emoji of a session's title while it works its ticket.
const WORKING: &str = "⚒️";
/// The emoji while it works a regression ticket: a check that tip verification found failing,
/// which holds `master` back until it is fixed.
const FIREFIGHTING: &str = "🚒";
/// The emoji while it works a justiciar ticket: an emergency that stops work for everyone.
const JUSTICIAR: &str = "🔥";
/// The emoji once its ticket is landed or closed.
const DONE: &str = "✅";
/// The emoji once it has given its ticket back unfinished.
const STOPPED: &str = "⛔";

/// The most named files the brief lists; the rest are counted.
const MAX_FILES: usize = 6;
/// The most dependencies the brief lists; the rest are counted.
const MAX_NEEDS: usize = 8;

/// The labels that call for a guide topic, and the topic. The first match wins.
const GUIDES: &[(&str, &str)] = &[
    ("justiciar", "justiciar"),
    ("graph-repair", "justiciar"),
    ("fleet", "justiciar"),
    ("regression", "regression"),
    ("review", "review"),
    ("review:inline", "review"),
    ("audit", "audit"),
    ("docs", "docs"),
    ("machine", "machine"),
    ("checks", "checks"),
    ("flaky", "checks"),
    ("incomplete", "checks"),
    ("cache-audit", "checks"),
];

/// The tree as the brief shows it.
pub struct TreeView<'a> {
    pub tree: &'a TreeId,
    pub path: &'a Path,
    pub branch: &'a str,
    /// The tip the tree was leased at, when known.
    pub at: Option<&'a Commit>,
    /// The newest commit the tree shares with `at`, when git could say.
    pub base: Option<Commit>,
    pub resumed: Option<&'a Resumed>,
    /// How `at` was chosen.
    pub how: &'a super::base::How,
    /// Whether the session is a CLI worker, which has no title to set and is told to read the
    /// `cli-worker` guide.
    pub cli: bool,
}

/// Aligns each label to one column.
fn lines(rows: &[(&str, String)]) -> String {
    let mut text = String::new();
    for (label, value) in rows {
        let line = format!("{label:<8} {value}");
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

fn short(commit: &Commit) -> &str {
    let text = commit.as_str();
    &text[..text.len().min(7)]
}

/// The first line of a text, trimmed.
fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("").trim()
}

/// The repository paths a ticket names in backquotes, in its body and then its acceptance.
pub fn named_files(ticket: &Ticket) -> Vec<String> {
    let mut files = ignite_hub::routes::dispatch::named_files(&ticket.body);
    for file in ignite_hub::routes::dispatch::named_files(&ticket.acceptance) {
        if !files.contains(&file) {
            files.push(file);
        }
    }
    files
}

/// `files` with each short path replaced by the tracked file it means (see
/// `resolve_named_file`), without repeats. A path that resolves to nothing stays as written.
pub fn resolved(files: Vec<String>, tracked: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for file in files {
        let file = ignite_hub::routes::dispatch::resolve_named_file(&file, tracked).unwrap_or(file);
        if !out.contains(&file) {
            out.push(file);
        }
    }
    out
}

/// The files a ticket names, resolved against the files tracked in `tree`. When the tree cannot
/// be listed, the paths stay as written.
fn tree_files(ticket: &Ticket, tree: &Path) -> Vec<String> {
    let files = named_files(ticket);
    if files.is_empty() {
        return files;
    }
    match ignite_git::tracked::files(tree) {
        Ok(tracked) => resolved(files, &tracked),
        Err(_) => files,
    }
}

/// The session title for a ticket: `[<ticket>] <title>` without the emoji.
pub fn title_of(brief: Option<&TicketBrief>, ticket: &TicketId) -> String {
    match brief {
        Some(brief) => format!("[{ticket}] {}", first_line(&brief.ticket.title)),
        None => format!("[{ticket}]"),
    }
}

/// The emoji of the title while `ticket` is worked: 🔥 for a justiciar ticket, 🚒 for a
/// regression ticket, else ⚒️.
fn working(ticket: &Ticket) -> &'static str {
    if ticket.labels.iter().any(|l| l == "justiciar") {
        JUSTICIAR
    } else if ticket.labels.iter().any(|l| l == "regression") {
        FIREFIGHTING
    } else {
        WORKING
    }
}

/// The guide displayed in the brief, including any instructions for a reverted landing.
fn guide(ticket: &Ticket) -> Option<&'static str> {
    if let Some(meta) = ticket.metadata.get("reverted")
        && meta.get("retained") != Some(&Value::Bool(true))
    {
        return Some("reverted");
    }
    guide_for_labels(ticket)
}

/// The guide topic the ticket's labels call for.
pub(super) fn guide_for_labels(ticket: &Ticket) -> Option<&'static str> {
    GUIDES
        .iter()
        .find(|(label, _)| ticket.labels.iter().any(|l| l == label))
        .map(|(_, topic)| *topic)
}

fn need_line(note: &DependencyNote) -> (String, Option<String>) {
    match &note.landed {
        Some(work) => {
            let commit = work.commits.last().map_or("", short);
            let files = (!work.files.is_empty()).then(|| {
                let shown: Vec<&str> = work
                    .files
                    .iter()
                    .take(MAX_FILES)
                    .map(String::as_str)
                    .collect();
                let more = work.files.len().saturating_sub(MAX_FILES);
                let more = if more > 0 {
                    format!(" (+{more})")
                } else {
                    String::new()
                };
                format!("  touched {}{more}", shown.join(", "))
            });
            (
                format!(
                    "{} landed {commit}: \"{}\"",
                    note.ticket,
                    first_line(&work.note)
                ),
                files,
            )
        }
        None => match &note.close_reason {
            Some(reason) => (
                format!("{} closed: \"{}\"", note.ticket, first_line(reason)),
                None,
            ),
            None => (format!("{} {}", note.ticket, first_line(&note.title)), None),
        },
    }
}

fn resumed_line(resumed: &Resumed) -> String {
    let commits = if resumed.commits == 1 {
        "commit"
    } else {
        "commits"
    };
    let mut line = format!("{} {commits}", resumed.commits);
    if !resumed.authors.is_empty() {
        let _ = write!(line, " by {}", resumed.authors.join(", "));
    }
    if resumed.last_saved {
        line.push_str("; the last is unfinished work saved at release");
    }
    line
}

fn tree_lines(rows: &mut Vec<(&'static str, String)>, brief: &TicketBrief, tree: &TreeView) {
    let behind = tree
        .at
        .zip(tree.base.as_ref())
        .filter(|(at, base)| *at != *base);
    let at = match (behind, tree.at) {
        (Some((at, base)), _) => format!("  on {}, behind {}", short(base), tree.how.phrase(at)),
        (None, Some(at)) => format!("  at {}", tree.how.phrase(at)),
        (None, None) => String::new(),
    };
    rows.push(("tree", format!("{}{at}", tree.path.display())));
    if let Some((at, _)) = behind {
        rows.push((
            "base",
            format!(
                "the saved commits are not rebased yet: `ignite sync` rebases them. Never reset \
                 or squash them onto {}, which would revert what landed since their base",
                short(at)
            ),
        ));
    }
    if let Some(target) = &brief.repair_target {
        rows.push((
            "train",
            format!(
                "{} generation {} at {}",
                target.pin.train.0,
                target.pin.generation,
                short(&target.pin.head)
            ),
        ));
        rows.push((
            "checks",
            "run `ignite test` on only the checks that hold the train, which the ticket names, \
             then `ignite land`, whose gate runs the builds and lints"
                .to_owned(),
        ));
    }
}

/// The brief that `ignite start` and `ignite brief` print.
pub fn render(brief: &TicketBrief, tree: &TreeView) -> String {
    let ticket = &brief.ticket;
    let mut rows: Vec<(&str, String)> = Vec::new();
    rows.push((
        "ticket",
        format!("{}  {}", ticket.id, first_line(&ticket.title)),
    ));
    // A reverted ticket's first line after its title says that its work is gone from the tip,
    // because a landing of only the fix once closed one with its feature still reverted.
    if let Some(line) = reverted_line(ticket) {
        let retained = ticket.metadata["reverted"]["retained"] == true;
        rows.push((if retained { "deferred" } else { "reverted" }, line));
    }
    tree_lines(&mut rows, brief, tree);
    if let Some(resumed) = tree.resumed {
        rows.push((
            "resumes",
            format!("{}: {}", tree.branch, resumed_line(resumed)),
        ));
    }
    if let Some(note) = &brief.codex_handoff {
        rows.push(("handoff", note.clone()));
    }
    if !tree.cli {
        rows.push((
            "title",
            format!("{} {}", working(ticket), title_of(Some(brief), &ticket.id)),
        ));
    }
    for (label, minutes) in [
        ("estimate", ticket.estimate_minutes),
        ("unfiled", ticket.unfiled_minutes),
    ] {
        if let Some(minutes) = minutes {
            rows.push((label, format!("{minutes} agent minutes")));
        }
    }
    let files = tree_files(ticket, tree.path);
    for (i, file) in files.iter().take(MAX_FILES).enumerate() {
        rows.push((if i == 0 { "files" } else { "" }, file.clone()));
    }
    if files.len() > MAX_FILES {
        let more = files.len() - MAX_FILES;
        rows.push(("", format!("(+{more} more in the ticket)")));
    }
    for note in brief.needs.iter().take(MAX_NEEDS) {
        let (line, touched) = need_line(note);
        rows.push(("needs", line));
        if let Some(touched) = touched {
            rows.push(("", touched));
        }
    }
    if brief.needs.len() > MAX_NEEDS {
        let more = brief.needs.len() - MAX_NEEDS;
        rows.push((
            "needs",
            format!("(+{more} more: ignite ticket show {})", ticket.id),
        ));
    }
    for (i, attachment) in brief.attachments.iter().enumerate() {
        let line = if attachment.removed_at.is_some() {
            attachment.summary()
        } else {
            format!(
                "{}: ignite ticket attachment get {} {}",
                attachment.summary(),
                ticket.id,
                attachment.name
            )
        };
        rows.push((if i == 0 { "images" } else { "" }, line));
    }
    if let Some(topic) = guide(ticket) {
        rows.push((
            "guide",
            format!("ignite guide {topic}   (read it before you change anything)"),
        ));
    }
    rows.push((
        "next",
        if tree.cli {
            "run `ignite guide cli-worker`, then cd to the tree, read the files and edit"
        } else {
            "set the title first, then cd to the tree, read the files and edit"
        }
        .to_owned(),
    ));
    let mut text = lines(&rows);
    append_bundle(&mut text, brief);
    if let Some(design) = &brief.epic_design {
        append_scoped_design(&mut text, ticket, design);
    }
    text
}

fn append_bundle(text: &mut String, brief: &TicketBrief) {
    use std::fmt::Write as _;
    if brief.companions.is_empty() {
        return;
    }
    text.push_str("\nThis tree holds a bundle. Make one clean commit for this task, then one for each task below in order. Run focused `ignite test` checks after each task. Run `ignite land` once at the end.\n");
    for task in &brief.companions {
        let _ = writeln!(text, "\n{}", title_of(Some(task), &task.ticket.id));
        if let Some(design) = &task.epic_design {
            append_scoped_design(text, &task.ticket, design);
        } else {
            let _ = writeln!(text, "{}\n{}", task.ticket.body, task.ticket.acceptance);
        }
    }
}

fn append_scoped_design(text: &mut String, ticket: &Ticket, design: &EpicDesign) {
    use std::fmt::Write as _;

    for (label, value) in [
        ("Task", &ticket.body),
        ("Acceptance", &ticket.acceptance),
        ("Ticket design", &ticket.design),
        ("Notes", &ticket.notes),
    ] {
        if !value.is_empty() {
            let _ = writeln!(text, "\n{label}\n{}", value.trim_end());
        }
    }
    if !design.text.is_empty() {
        let _ = writeln!(text, "\nDesign from {}\n{}", design.epic, design.text);
    }
    if !design.unresolved.is_empty() {
        let _ = writeln!(
            text,
            "\n{} has no unique design section for {}. Read the full design with `ignite ticket show {}`.",
            design.epic,
            design.unresolved.join(", "),
            design.epic
        );
    }
}

/// For a ticket whose landing a tip round reverted: that its work is no longer on the tip, the
/// command that applies it again, and the checks that failed with the landing.
fn reverted_line(ticket: &Ticket) -> Option<String> {
    let reverted = ticket.metadata.get("reverted")?;
    let checks: Vec<&str> = reverted
        .get("checks")
        .and_then(Value::as_array)
        .map_or_default(|checks| checks.iter().filter_map(Value::as_str).collect());
    if reverted["retained"] == true {
        return Some(format!(
            "The release train excluded this landing after {} failed. Repair it in place on staging. Do not reapply the commits.",
            checks.join(", ")
        ));
    }
    let mark = Mark::of(&ticket.metadata)?;
    Some(format!(
        "{} Checks failed at the tip: {}.",
        mark.opening(),
        checks.join(", ")
    ))
}

/// The brief as one JSON object, for `--json`.
pub fn json(brief: &TicketBrief, tree: &TreeView) -> Value {
    json!({
        "ticket": brief.ticket,
        "repair_target": brief.repair_target,
        "companions":brief.companions,
        "epic_design": brief.epic_design,
        "needs": brief.needs,
        "tree": tree.tree,
        "path": tree.path,
        "branch": tree.branch,
        "at": tree.at,
        "base": tree.base,
        "resumed": tree.resumed.map(|r| json!({
            "commits": r.commits, "authors": r.authors, "last_saved": r.last_saved,
        })),
        "files": tree_files(&brief.ticket, tree.path),
        "guide": guide(&brief.ticket),
        "title": format!(
            "{} {}",
            working(&brief.ticket),
            title_of(Some(brief), &brief.ticket.id)
        ),
    })
}

/// The reply when every ticket tree is leased.
pub fn waiting_for_tree(handle: Handle) -> Reply {
    let text = lines(&[
        (
            "waiting",
            "every ticket tree is leased; one is freed at the next landing or release".to_owned(),
        ),
        (
            "next",
            format!("ignite wait {handle}, then run this ignite start again"),
        ),
    ]);
    Reply {
        exit: Exit::Running,
        text,
        json: Some(json!({"waiting": "tree", "handle": handle})),
        handle: Some(handle),
    }
}

fn saved_line(saved: &Saved) -> String {
    let commits = if saved.commits == 1 {
        "commit"
    } else {
        "commits"
    };
    let mut line = format!("{} {commits}", saved.commits);
    if !saved.uncommitted.is_empty() {
        let files = if saved.uncommitted.len() == 1 {
            "file"
        } else {
            "files"
        };
        let _ = write!(line, " and {} uncommitted {files}", saved.uncommitted.len());
    }
    format!("{line} as {}", saved.branch)
}

/// The reply to a release that went through.
pub fn released(
    ticket: &TicketId,
    tree: &TreeId,
    saved: &Saved,
    title: &str,
    reset: Option<Error>,
) -> Reply {
    let mut rows = vec![
        ("saved", saved_line(saved)),
        (
            "released",
            format!("{ticket}; {tree} is free; do not use this path again"),
        ),
    ];
    if let Some(error) = reset {
        rows.push(("reset", format!("{tree} failed: {error}")));
    }
    rows.push(("title", format!("{STOPPED} {title}")));
    Reply {
        exit: Exit::Success,
        text: lines(&rows),
        json: Some(json!({
            "released": ticket, "tree": tree, "branch": saved.branch,
            "commits": saved.commits, "uncommitted": saved.uncommitted,
        })),
        handle: None,
    }
}

/// The reply to a close that went through.
pub fn closed(
    ticket: &TicketId,
    tree: &TreeId,
    reason: &str,
    title: &str,
    dropped: Option<Error>,
    reset: Option<Error>,
) -> Reply {
    let mut rows = vec![(
        "closed",
        format!(
            "{ticket}: {}; {tree} is free; do not use this path again",
            first_line(reason)
        ),
    )];
    if let Some(error) = dropped {
        rows.push((
            "branch",
            format!("the saved branch was not deleted: {error}"),
        ));
    }
    if let Some(error) = reset {
        rows.push(("reset", format!("{tree} failed: {error}")));
    }
    rows.push(("title", format!("{DONE} {title}")));
    rows.push(("next", "nothing; wait for your next ticket".to_owned()));
    Reply {
        exit: Exit::Success,
        text: lines(&rows),
        json: Some(json!({"closed": ticket, "tree": tree, "reason": reason})),
        handle: None,
    }
}

/// The reply to a release or close of a ticket that was already closed at the hub by hand.
pub fn already_closed(
    ticket: &TicketId,
    tree: &TreeId,
    title: &str,
    reset: Option<Error>,
) -> Reply {
    let mut rows = vec![(
        "closed",
        format!("{ticket} was already closed; {tree} freed; do not use this path again"),
    )];
    if let Some(error) = reset {
        rows.push(("reset", format!("{tree} failed: {error}")));
    }
    rows.push(("title", format!("{DONE} {title}")));
    rows.push(("next", "nothing; wait for your next ticket".to_owned()));
    Reply {
        exit: Exit::Success,
        text: lines(&rows),
        json: Some(json!({"closed": ticket, "tree": tree, "already_closed": true})),
        handle: None,
    }
}

/// The reply to a release or close of a ticket that the hub no longer holds for the session,
/// because it was reopened or reassigned there. The work is saved and the tree freed, but the
/// hub recorded nothing from the session.
pub fn not_held(
    ticket: &TicketId,
    tree: &TreeId,
    saved: &Saved,
    title: &str,
    reset: Option<Error>,
) -> Reply {
    let mut rows = vec![
        ("saved", saved_line(saved)),
        (
            "released",
            format!(
                "{ticket} was no longer yours at the hub, so it recorded nothing; {tree} is \
                 free; do not use this path again"
            ),
        ),
    ];
    if let Some(error) = reset {
        rows.push(("reset", format!("{tree} failed: {error}")));
    }
    rows.push(("title", format!("{STOPPED} {title}")));
    Reply {
        exit: Exit::Success,
        text: lines(&rows),
        json: Some(json!({
            "released": ticket, "tree": tree, "branch": saved.branch, "not_held": true,
        })),
        handle: None,
    }
}

#[cfg(test)]
mod resolve_tests {
    use super::resolved;

    #[test]
    fn the_brief_restores_only_this_landing_from_a_range() {
        let mut ticket = crate::claim::fakes::ticket("Tq.48", "Counter names", "");
        ticket.metadata.insert(
            "reverted".into(),
            serde_json::json!({
                "revert": "abcdef0", "range": true, "landed": ["1111111", "2222222"],
                "checks": ["rust:a::b"]
            }),
        );
        let line = super::reverted_line(&ticket).unwrap();
        assert!(
            line.contains("`git cherry-pick -x 1111111 2222222`"),
            "{line}"
        );
    }

    #[test]
    fn retained_work_is_repaired_without_reapplying_it() {
        let mut ticket = crate::claim::fakes::ticket("Tq.48", "Counter names", "");
        ticket.metadata.insert(
            "reverted".into(),
            serde_json::json!({
                "revert":"abcdef0", "range":true, "landed":["1111111"],
                "checks":["rust:a::b"], "retained":true
            }),
        );
        let line = super::reverted_line(&ticket).unwrap();
        assert!(line.contains("in place on staging"));
        assert!(!line.contains("git cherry-pick"));
        assert_ne!(super::guide(&ticket), Some("reverted"));
    }

    #[test]
    fn short_paths_become_the_tracked_files_they_mean() {
        let tracked = [
            "rust/crates/scene/src/a.rs".to_owned(),
            "docs/b.md".to_owned(),
        ];
        let files = [
            "scene/src/a.rs",
            "rust/crates/scene/src/a.rs",
            "docs/b.md",
            "x/y.rs",
        ]
        .map(str::to_owned)
        .to_vec();
        assert_eq!(
            resolved(files, &tracked),
            ["rust/crates/scene/src/a.rs", "docs/b.md", "x/y.rs"]
        );
    }
}
