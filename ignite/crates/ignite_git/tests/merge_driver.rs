//! A replay merges a file with the driver that `.gitattributes` names for it, so that two
//! additions at one place are no conflict in a landing.

mod support;

use std::fs;

use ignite_core::traits::{Git, Rebase};
use ignite_git::GitCli;
use support::{Scratch, commit_all, git, init, write};

#[test]
fn a_replay_uses_the_merge_driver_of_the_file() {
    for named in [true, false] {
        let scratch = Scratch::new(&format!("merge-driver-{named}"));
        let repo = scratch.path("repo");
        fs::create_dir_all(&repo).unwrap();
        init(&repo);
        // Keeps both sides' lines, as a script of the repository does for its own lists.
        let driver = "git merge-file --union %A %O %B";
        if named {
            git(&repo, &["config", "merge.additions.driver", driver]);
        }
        write(&repo, ".gitattributes", "list merge=additions\n");
        write(&repo, "list", "first\n");
        let base = commit_all(&repo, "base");
        write(&repo, "list", "first\nmine\n");
        let change = commit_all(&repo, "change");
        git(&repo, &["checkout", "-q", base.as_str()]);
        write(&repo, "list", "first\nlanded\n");
        let tip = commit_all(&repo, "landed");
        git(&repo, &["checkout", "-q", change.as_str()]);
        let cli = GitCli {
            repo: repo.clone(),
            remote: "origin".to_owned(),
        };

        let replayed = cli.replay(&repo, &change, &tip).unwrap();

        match replayed {
            Rebase::Clean { head, .. } if named => {
                let list = git(&repo, &["show", &format!("{head}:list")]);
                assert_eq!(list.trim(), "first\nlanded\nmine");
            }
            Rebase::Conflict { files } if !named => assert_eq!(files, ["list"]),
            other => panic!("driver named: {named}, replay: {other:?}"),
        }
        assert_eq!(support::head(&repo), change, "the ticket's checkout moved");
    }
}

/// Git writes a driver's inputs beside the checkout while a landing replays in a tree whose
/// gate runs, so they must not look like a change to the tree.
#[test]
fn the_inputs_of_a_merge_driver_are_no_part_of_the_tree() {
    for ignored in [false, true] {
        let scratch = Scratch::new(&format!("merge-files-{ignored}"));
        let repo = scratch.path("repo");
        fs::create_dir_all(&repo).unwrap();
        init(&repo);
        if ignored {
            write(&repo, ".gitignore", "/.merge_file_*\n");
        }
        write(&repo, "list", "first\n");
        commit_all(&repo, "base");
        let cli = GitCli {
            repo: repo.clone(),
            remote: "origin".to_owned(),
        };
        let paths = [String::new()];
        let key = cli.tree_id(&repo).unwrap();
        let listed = cli.object_ids(&repo, &paths).unwrap();

        write(&repo, ".merge_file_abc123", "theirs\n");

        assert_eq!(cli.tree_id(&repo).unwrap(), key, "ignored: {ignored}");
        assert_eq!(cli.object_ids(&repo, &paths).unwrap(), listed);

        write(&repo, "new", "mine\n");

        assert_ne!(cli.tree_id(&repo).unwrap(), key, "ignored: {ignored}");
        assert_ne!(cli.object_ids(&repo, &paths).unwrap(), listed);
    }
}
