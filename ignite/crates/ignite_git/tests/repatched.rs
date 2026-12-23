//! Which files' patches differ between two versions of a change, against a temporary repository,
//! as a landing asks after a worker rebased and resolved a conflict.

mod support;

use std::fs;
use std::path::PathBuf;

use ignite_core::ids::Commit;
use ignite_core::traits::Git;
use ignite_git::GitCli;
use support::{Scratch, commit_all, git, init, write};

const LINES: &str = "one\ntwo\nthree\nfour\nfive\n";

/// A change to `code`, `notes` and `gone` on an old base, and a newer base that edited another
/// line of `code`, the same line of `notes`, and `other`.
struct History {
    _scratch: Scratch,
    repo: PathBuf,
    old: Commit,
    change: Commit,
    new: Commit,
}

fn history(name: &str) -> History {
    let scratch = Scratch::new(name);
    let repo = scratch.path("repo");
    fs::create_dir_all(&repo).unwrap();
    init(&repo);
    for file in ["code", "notes", "gone", "other"] {
        write(&repo, file, LINES);
    }
    let old = commit_all(&repo, "old base");
    write(&repo, "code", &LINES.replace("one", "mine"));
    write(&repo, "notes", &LINES.replace("one", "mine"));
    fs::remove_file(repo.join("gone")).unwrap();
    let change = commit_all(&repo, "change");
    git(&repo, &["checkout", "-q", old.as_str()]);
    write(&repo, "code", &LINES.replace("five", "theirs"));
    write(&repo, "notes", &LINES.replace("one", "theirs"));
    write(&repo, "other", "theirs\n");
    let new = commit_all(&repo, "new base");
    History {
        _scratch: scratch,
        repo,
        old,
        change,
        new,
    }
}

impl History {
    /// The files repatched by a new version of the change whose `code` and `notes` hold these.
    fn repatched(&self, code: &str, notes: &str) -> Vec<String> {
        write(&self.repo, "code", code);
        write(&self.repo, "notes", notes);
        let _ = fs::remove_file(self.repo.join("gone"));
        let head = commit_all(&self.repo, "rebased");
        let git = GitCli {
            repo: self.repo.clone(),
            remote: "origin".to_owned(),
        };
        git.repatched(&self.repo, (&self.old, &self.change), (&self.new, &head))
            .unwrap()
    }
}

#[test]
fn only_the_resolved_file_is_repatched() {
    let history = history("repatched-resolved");
    let merged = LINES.replace("one", "mine").replace("five", "theirs");
    let both = LINES.replace("one", "both");
    assert_eq!(history.repatched(&merged, &both), ["notes"]);
}

/// A conflict is reported even when the resolution is one side's text, and an edit made after
/// the rebase is reported in a file that merged by itself.
#[test]
fn a_conflict_and_a_later_edit_are_both_repatched() {
    let history = history("repatched-edited");
    let edited = LINES.replace("one", "mine too").replace("five", "theirs");
    let mine = LINES.replace("one", "mine");
    assert_eq!(history.repatched(&edited, &mine), ["code", "notes"]);
}
