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
