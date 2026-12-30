//! A replay that keeps both sides' lines where each only added some.

mod support;

use std::fs;

use ignite_core::ids::Commit;
use ignite_core::traits::{Git, Rebase};
use ignite_git::GitCli;
use support::{Scratch, commit_all, git, write};

const LIST: &str = "match x {\n    A => 1,\n    B => 2,\n    _ => 0,\n}\n";

/// Lands `landed` and then replays `mine` of the same base onto it; each is (file, text).
/// Returns the text of `list.rs` in the replayed commit, or `None` for a conflict.
fn replay(name: &str, landed: &[(&str, &str)], mine: &[(&str, &str)]) -> Option<String> {
    let scratch = Scratch::new(name);
    let repo = scratch.0.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    write(&repo, "list.rs", LIST);
    write(&repo, "notes.txt", LIST);
    let base = commit_all(&repo, "base");
    let commit = |files: &[(&str, &str)]| -> Commit {
        git(&repo, &["checkout", "-q", "--detach", base.as_str()]);
        for (file, text) in files {
            write(&repo, file, text);
        }
        commit_all(&repo, "a change")
    };
    let (tip, head) = (commit(landed), commit(mine));
    let cli = GitCli {
        repo: repo.clone(),
        remote: "origin".to_owned(),
    };
    let rust = |path: &str| path.ends_with(".rs");
    match cli.replay_additions(&repo, &head, &tip, &rust).unwrap() {
        Rebase::Clean { head, .. } => Some(git(&repo, &["show", &format!("{head}:list.rs")])),
        Rebase::Conflict { .. } => None,
    }
}

fn with_arm(arm: &str) -> String {
    LIST.replace("    _ =>", &format!("    {arm},\n    _ =>"))
}

#[test]
fn two_arms_added_at_one_place_are_both_kept_the_landed_one_first() {
    let (c, d) = (with_arm("C => 3"), with_arm("D => 4"));
    let merged = replay("additions-both", &[("list.rs", &c)], &[("list.rs", &d)]);
    assert_eq!(
        merged.unwrap().trim_end(),
        with_arm("C => 3,\n    D => 4").trim_end()
    );
}

#[test]
fn a_line_edited_beside_the_other_addition_still_conflicts() {
    let (edited, added) = (LIST.replace("B => 2", "B => 20"), with_arm("D => 4"));
    for (name, landed, mine) in [
        ("additions-landed-edit", &edited, &added),
        ("additions-own-edit", &added, &edited),
    ] {
        assert_eq!(
            replay(name, &[("list.rs", landed)], &[("list.rs", mine)]),
            None
        );
    }
}

#[test]
fn one_file_that_does_not_qualify_refuses_the_whole_replay() {
    let (c, d) = (with_arm("C => 3"), with_arm("D => 4"));
    let merged = replay(
        "additions-mixed",
        &[("list.rs", &c), ("notes.txt", &c)],
        &[("list.rs", &d), ("notes.txt", &d)],
    );
    assert_eq!(merged, None);
}

/// Two new files of one name have no base to have only added lines to.
#[test]
fn a_file_both_sides_created_still_conflicts() {
    let merged = replay(
        "additions-new-file",
        &[("new.rs", "one\n")],
        &[("new.rs", "two\n")],
    );
    assert_eq!(merged, None);
}
