//! Landings whose formatters change files, and landings with nothing to format.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::config::LandMode;
use ignite_core::protocol::client::{Exit, Reply};

use super::fakes::{TestGit, edits};
use super::{World, world};
use crate::land::Landing;
use crate::land::format::{Formatted, Formatter, LINT_SUBJECT, SUBJECT};
use crate::land::records::Records;

/// Formatters that rewrite `fixes` when the landing changes any file, committing through the
/// fake git, and record the files they were given.
pub(super) struct FakeFormat {
    git: Arc<TestGit>,
    fixes: Vec<(&'static str, &'static str)>,
    pub(super) given: Mutex<Vec<Vec<String>>>,
    pub(super) steps: Mutex<Vec<String>>,
    pub(super) fails: AtomicBool,
    /// What the lint fixes rewrite, and the failed checks each was asked to fix.
    lint_fixes: Mutex<Vec<(&'static str, &'static str)>>,
    asked_to_fix: Mutex<Vec<Vec<String>>>,
}

impl Formatter for FakeFormat {
    fn format(&self, tree: &Path, changed: &[String]) -> Formatted {
        self.given.lock().unwrap().push(changed.to_vec());
        if let Some(step) = crate::steps::current().and_then(|activity| activity.view().step) {
            self.steps.lock().unwrap().push(step);
        }
        let failed = self.fails.load(Ordering::Relaxed);
        Formatted {
            ran: vec!["rustfmt {files}".to_owned(), "mdformat {files}".to_owned()],
            failed: if failed {
                vec![("rustfmt {files}".to_owned(), "formatter failed".to_owned())]
            } else {
                Vec::new()
            },
            commit: (!self.fixes.is_empty()).then(|| self.git.commit_on(tree, &self.fixes)),
            fixed: None,
        }
    }

    fn fix_lints(&self, tree: &Path, failed: &[String], _changed: &[String]) -> Formatted {
        self.asked_to_fix.lock().unwrap().push(failed.to_vec());
        let fixes = self.lint_fixes.lock().unwrap();
        Formatted {
            fixed: (!fixes.is_empty()).then(|| self.git.commit_on(tree, &fixes)),
            ..Formatted::default()
        }
    }
}

/// The default world with the formatters `fixes` on the machine.
pub(super) fn format_world(fixes: Vec<(&'static str, &'static str)>) -> (World, Arc<FakeFormat>) {
    let mut world = world();
    let format = Arc::new(FakeFormat {
        git: world.git.clone(),
        fixes,
        given: Mutex::new(Vec::new()),
        steps: Mutex::new(Vec::new()),
        fails: AtomicBool::new(false),
        lint_fixes: Mutex::new(Vec::new()),
        asked_to_fix: Mutex::new(Vec::new()),
    });
    let pause_clock = world.clock.clone();
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: Records::new(&world.records),
        express: None,
        format: Some(format.clone()),
        pause: Arc::new(move |seconds| pause_clock.advance(seconds)),
        emergency_db: None,
    });
    (world, format)
}

#[test]
fn a_landing_with_misformatted_rust_and_markdown_files_lands_with_a_format_commit() {
    let (world, format) = format_world(vec![("a.rs", "fn a() {}"), ("doc.md", "* item")]);
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("a.rs", "fn  a() {}"), ("doc.md", "*  item")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("2 formatters ran: committed"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains(SUBJECT), "{}", reply.text);
    assert_eq!(
        *format.given.lock().unwrap(),
        [vec!["a.rs".to_owned(), "doc.md".to_owned()]]
    );
    // What landed is the formatted text of both files.
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    let repo = world.git.repo.lock().unwrap();
    let landed = &repo.files[&pushes[0].1];
    let formatted = edits(&[("a.rs", "fn a() {}"), ("doc.md", "* item")]);
    assert_eq!(landed["a.rs"], formatted["a.rs"]);
    assert_eq!(landed["doc.md"], formatted["doc.md"]);
}

#[test]
fn a_landing_with_nothing_to_format_adds_no_commit() {
    let (world, format) = format_world(Vec::new());
    world.hold("tree-01", "t.1", "local_a", &[("a.rs", "fn a() {}")]);
    let head =
        world.git.repo.lock().unwrap().checked_out[Path::new("/ignite-test-trees/tree-01")].clone();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("2 formatters ran: nothing to change"),
        "{}",
        reply.text
    );
    assert_eq!(format.given.lock().unwrap().len(), 1);
    assert_eq!(
        world.git.pushes()[0].1,
        head,
        "the branch's own commit landed"
    );
}

#[test]
fn the_formatters_run_once_however_many_passes_the_landing_takes() {
    let (world, format) = format_world(vec![("a.rs", "fn a() {}")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.rs", "fn  a() {}")]);
    // Another machine lands just before the first push, so the landing takes a second pass.
    world
        .git
        .landed_before_push
        .lock()
        .unwrap()
        .push_back(vec![("c.txt", "c by another")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(format.given.lock().unwrap().len(), 1);
    let pushes = world.git.pushes();
    let repo = world.git.repo.lock().unwrap();
    assert_eq!(
        repo.files[&pushes[0].1]["a.rs"],
        edits(&[("a.rs", "fn a() {}")])["a.rs"],
        "the rebase carried the format commit"
    );
}

#[test]
fn an_already_formatted_change_reuses_the_exact_check() {
    let (mut world, format) = format_world(Vec::new());
    world.ctx.config.land.mode = ignite_core::config::LandMode::Verdict;
    world.hold("tree-01", "t.1", "local_a", &[("a.rs", "fn a() {}")]);
    super::verdict::store_verdict(&world, &super::verdict::base_of(&world));

    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(format.given.lock().unwrap().len(), 1);
    assert!(world.gate.judged.lock().unwrap().is_empty());
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
}

/// A world whose landing changes `a.txt` to the text that fails `unit:a`, with `said` as what
/// the check reports, and whose lint fixes write `fix` to it.
fn linted_world(fix: Option<&'static str>, said: &str) -> (World, Arc<FakeFormat>) {
    let (world, format) = format_world(Vec::new());
    let broken = ("unit:a", "a.txt", "lint");
    world.gate.broken_by.lock().unwrap().push(broken);
    *world.gate.diagnostic.lock().unwrap() = Some(said.to_owned());
    format
        .lint_fixes
        .lock()
        .unwrap()
        .extend(fix.map(|text| ("a.txt", text)));
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "lint")]);
    (world, format)
}

const LINT: &str = "warning: unneeded `return`\n  = note: `#[warn(clippy::needless_return)]`";

fn refused_lints(reply: &Reply) -> serde_json::Value {
    reply.json.as_ref().unwrap()["refused_for"]["lints"].clone()
}

#[test]
fn a_landing_whose_lint_a_fix_removes_lands_with_the_fix_in_its_own_commit() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let (mut world, format) = linted_world(Some("clean"), LINT);
        world.ctx.config.land.mode = mode;

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{mode:?}: {}", reply.text);
        assert!(reply.text.contains(LINT_SUBJECT), "{}", reply.text);
        assert_eq!(*format.asked_to_fix.lock().unwrap(), [["unit:a"]]);
        let pushes = world.git.pushes();
        let repo = world.git.repo.lock().unwrap();
        assert_eq!(
            repo.files[&pushes[0].1]["a.txt"],
            edits(&[("a.txt", "clean")])["a.txt"]
        );
    }
}

#[test]
fn a_lint_that_no_fix_changes_refuses_and_is_named() {
    let (world, format) = linted_world(None, LINT);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(format.asked_to_fix.lock().unwrap().len(), 1);
    assert_eq!(
        refused_lints(&reply),
        serde_json::json!(["clippy::needless_return"])
    );
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_compile_error_is_refused_after_one_attempt_to_fix_it_and_is_named() {
    let said = "error[E0308]: mismatched types";
    // The fix changes the file, and the check still fails on it.
    let (world, format) = linted_world(Some("still lint"), said);
    let broken = ("unit:a", "a.txt", "still lint");
    world.gate.broken_by.lock().unwrap().push(broken);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(format.asked_to_fix.lock().unwrap().len(), 1);
    assert_eq!(refused_lints(&reply), serde_json::json!(["E0308"]));
    assert!(world.git.pushes().is_empty());
}
