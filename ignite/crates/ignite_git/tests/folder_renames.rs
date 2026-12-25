//! A file that one side adds to a folder the other side renamed moves with the folder, so that
//! it is no conflict in a landing.

mod support;

use std::fs;

use ignite_core::traits::{Git, Rebase};
use ignite_git::{GitCli, worktree};
use support::{Scratch, commit_all, git, init, write};

#[test]
fn a_rebase_and_a_replay_move_a_new_file_with_its_renamed_folder() {
    let scratch = Scratch::new("folder-renames");
    let repo = scratch.path("repo");
    fs::create_dir_all(&repo).unwrap();
    init(&repo);
    for name in ["one", "two", "three"] {
        write(
            &repo,
            &format!("old/{name}"),
            &format!("the text of {name}\n"),
        );
    }
    let base = commit_all(&repo, "base");
    git(&repo, &["mv", "old", "new"]);
    let change = commit_all(&repo, "rename the folder");
    git(&repo, &["checkout", "-q", base.as_str()]);
    write(&repo, "old/four", "landed meanwhile\n");
    let tip = commit_all(&repo, "add a file to the old folder");
    let tree = scratch.path("tree");
    worktree::add(&repo, &tree, "ticket", &change).unwrap();
    // The `git rebase` of a worker reads the same setting.
    let set = git(&tree, &["config", "--local", "merge.directoryRenames"]);
    assert_eq!(set.trim(), "true");
    let cli = GitCli {
        repo: repo.clone(),
        remote: "origin".to_owned(),
    };

    let replayed = cli.replay(&tree, &change, &tip).unwrap();
    let rebased = cli.rebase_onto(&tree, &tip).unwrap();

    for result in [replayed, rebased] {
        let Rebase::Clean { head, .. } = result else {
            panic!("{result:?}");
        };
        let files = git(&repo, &["ls-tree", "-r", "--name-only", head.as_str()]);
        let files: Vec<&str> = files.lines().collect();
        assert_eq!(files, ["new/four", "new/one", "new/three", "new/two"]);
    }
}
