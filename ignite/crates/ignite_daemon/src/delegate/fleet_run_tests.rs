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

fn git_in(root: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}
