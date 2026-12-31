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
    // A merge driver that cannot merge, as a repository's own driver may for what it does not
    // understand: it leaves the file with none of git's markers.
    write(&repo, ".gitattributes", "*.rs merge=refusing\n");
    git(&repo, &["config", "merge.refusing.driver", "false"]);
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
    let rust = |path: &str| path != "notes.txt";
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

#[test]
fn an_addition_inside_a_block_the_other_side_deleted_still_conflicts() {
    let block = "match x {\n    A => 1,\n    B => 2,\n    _ => 0,\n}\n";
    let inside = LIST.replace("B => 2,", "B => 2,\n    D => 4,");
    let deleted = LIST.replace(block, "");
    for (name, landed, mine) in [
        ("additions-landed-delete", &deleted, &inside),
        ("additions-own-delete", &inside, &deleted),
    ] {
        assert_eq!(
            replay(name, &[("list.rs", landed)], &[("list.rs", mine)]),
            None
        );
    }
}

#[test]
fn a_file_one_side_moved_still_conflicts() {
    let (c, d) = (with_arm("C => 3"), with_arm("D => 4"));
    let scratch = Scratch::new("additions-moved");
    let repo = scratch.0.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    write(&repo, "list.rs", LIST);
    let base = commit_all(&repo, "base");
    git(&repo, &["mv", "list.rs", "moved.rs"]);
    write(&repo, "moved.rs", &c);
    let tip = commit_all(&repo, "move");
    git(&repo, &["checkout", "-q", "--detach", base.as_str()]);
    write(&repo, "list.rs", &d);
    let head = commit_all(&repo, "add");
    let cli = GitCli {
        repo: repo.clone(),
        remote: "origin".to_owned(),
    };
    let replayed = cli.replay_additions(&repo, &head, &tip, &|_| true).unwrap();
    assert!(matches!(replayed, Rebase::Conflict { .. }));
}
