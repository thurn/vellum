use ignite_core::ids::{CloudSessionId, Commit, TicketId};

use super::*;

fn fleet_run(keep: &[&str]) -> FleetRun {
    FleetRun {
        commit: Commit::new("a".repeat(40)).unwrap(),
        class: "batch".to_owned(),
        hang_limit_s: 6 * 3600,
        keep: keep.iter().map(|k| (*k).to_owned()).collect(),
    }
}

#[test]
fn the_command_runs_under_ignite_run_with_the_sessions_class_and_limit_and_relays_progress() {
    let run = fleet_run(&[]);
    let job = DelegationJob {
        id: "d1-1".to_owned(),
        name: RUN_DELEGATE.to_owned(),
        args: vec!["sh".to_owned(), "-c".to_owned(), "make ingest".to_owned()],
        ticket: TicketId::new("T1.2").unwrap(),
        session: CloudSessionId::new("cse_aaaaaaaaaaaaaaaaaaaa").unwrap(),
        run: Some(run.clone()),
    };
    let command = command_for(
        &job,
        &run,
        Path::new("/bin/ignite"),
        Path::new("/s/d1-1.progress"),
    );
    let expected = "/bin/ignite run --class batch --ticket T1.2 --hang-limit 21600 -- \
                    /bin/ignite internal relay-progress /s/d1-1.progress -- sh -c";
    assert_eq!(command[..command.len() - 1].join(" "), expected);
    assert_eq!(command.last().unwrap(), "make ingest");
}

#[test]
fn only_changes_under_the_kept_paths_go_back() {
    let root = ignite_core::test_files::temp_dir().join("fleet-run-kept");
    std::fs::create_dir_all(root.join("cards/a")).unwrap();
    let git = |args: &[&str]| git_in(&root, args);
    git(&["init", "--quiet", "-b", "staging"]);
    git(&["config", "user.name", "Test"]);
    git(&["config", "user.email", "test@example.com"]);
    std::fs::write(root.join("cards/a/gone.rs"), "old").unwrap();
    std::fs::write(root.join("other.rs"), "old").unwrap();
    git(&["add", "."]);
    git(&["commit", "--quiet", "-m", "base"]);
    std::fs::write(root.join("cards/a/new.rs"), "new").unwrap();
    std::fs::remove_file(root.join("cards/a/gone.rs")).unwrap();
    std::fs::write(root.join("other.rs"), "changed").unwrap();

    let (files, contents, deleted, note) = kept(&root, &fleet_run(&["cards/a"]), 0);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "cards/a/new.rs");
    assert_eq!(contents, vec![b"new".to_vec()]);
    assert_eq!(deleted, ["cards/a/gone.rs"]);
    assert_eq!(note, None);
    let (files, _, deleted, _) = kept(&root, &fleet_run(&[]), 0);
    assert!(
        files.is_empty() && deleted.is_empty(),
        "a run that keeps nothing sends nothing"
    );
}

#[cfg(unix)]
mod execution {
    use std::cell::RefCell;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Arc;

    use ignite_core::fakes::FakeBuilds;
    use ignite_core::fleet::{FleetNotice, TreeSettings};
    use ignite_core::protocol::delegation::decode;
    use ignite_store::local;

    use crate::trees::tests::Fixture;

    use super::*;

    fn set_root(db: &rusqlite::Connection, root: &Path) {
        let notice = FleetNotice {
            trees: TreeSettings {
                trees_root: Some(root.display().to_string()),
                ..Default::default()
            },
            ..Default::default()
        };
        crate::fleet_notice::write(db, &notice).unwrap();
    }

    struct Hub<'a> {
        job: RefCell<Option<DelegationJob>>,
        sent: RefCell<Vec<u8>>,
        db: &'a rusqlite::Connection,
        next_root: PathBuf,
    }

    impl DelegateHub for Hub<'_> {
        fn next(&self, _: &DelegationAsk) -> Result<Option<DelegationJob>> {
            Ok(self.job.borrow_mut().take())
        }

        fn finish(&self, _: &str, body: &[u8]) -> Result<()> {
            self.sent.borrow_mut().extend_from_slice(body);
            Ok(())
        }
    }

    impl FleetRunHub for Hub<'_> {
        fn progress(&self, _: &str, _: &str) -> Result<()> {
            set_root(self.db, &self.next_root);
            Ok(())
        }
    }

    #[test]
    fn a_fleet_run_returns_its_artifact_and_cleans_up_under_the_configured_tree_root() {
        let fixture = Fixture::new(0, 1);
        let root = fixture.repo.parent().unwrap();
        let state = root.join("state");
        let builds = root.join("builds");
        fs::create_dir(&state).unwrap();
        fs::create_dir(&builds).unwrap();
        let db_path = state.join("local.db");
        let db = local::open(&db_path).unwrap();
        set_root(&db, &builds);
        let ignite = root.join("fake-ignite");
        // Stand in for the scheduler and relay so the job can run without a daemon.
        fs::write(
            &ignite,
            r#"#!/bin/sh
set -eu
shift 8
printf 'building\n' > "$4"
shift 5
exec "$@"
"#,
        )
        .unwrap();
        fs::set_permissions(&ignite, fs::Permissions::from_mode(0o700)).unwrap();

        let runner = FleetRunner {
            trees: Trees::new(
                fixture.trees.config().clone(),
                local::open(&db_path).unwrap(),
                fixture.clock.clone(),
                Arc::new(FakeBuilds::default()),
            ),
            machine: "testbox".to_owned(),
            ignite,
        };
        let artifact = "target/artifact.txt";
        let job = DelegationJob {
            id: "d1-1".to_owned(),
            name: RUN_DELEGATE.to_owned(),
            args: ["sh", "-c", "mkdir target && pwd -P > target/artifact.txt"]
                .map(str::to_owned)
                .into(),
            ticket: TicketId::new("T1.2").unwrap(),
            session: CloudSessionId::new("cse_aaaaaaaaaaaaaaaaaaaa").unwrap(),
            run: Some(FleetRun {
                commit: fixture.tip(),
                ..fleet_run(&[artifact])
            }),
        };
        let hub = Hub {
            job: RefCell::new(Some(job)),
            sent: RefCell::default(),
            db: &db,
            next_root: root.join("new-builds"),
        };

        assert!(runner.round(&hub).unwrap());
        let sent = hub.sent.borrow();
        let (result, contents) = decode(&sent).unwrap();
        assert_eq!(result.error, None);
        assert_eq!(result.exit, Some(0), "{result:?}");
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].path, artifact);
        let scratch = builds.join(".fleet-runs");
        let tree = scratch.join("d1-1");
        assert_eq!(contents, [format!("{}\n", tree.display()).as_bytes()]);
        assert_eq!(runner.trees.root(), hub.next_root);
        assert!(fs::read_dir(&scratch).unwrap().next().is_none());
        assert!(
            ignite_git::worktree::list(&fixture.repo)
                .unwrap()
                .iter()
                .all(|entry| entry.path != tree)
        );
        assert!(!state.join("fleet-runs").exists());
        assert!(!state.join(".fleet-runs").exists());
    }
}

fn git_in(root: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}
