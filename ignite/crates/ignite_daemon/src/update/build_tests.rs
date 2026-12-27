use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use super::super::tests::{commit, tempdir};
use super::*;

#[test]
fn the_release_build_is_an_agent_command_with_a_hang_limit() {
    let workspace = Path::new("/tmp/update-tree/ignite");
    let target = workspace.join(CACHED_TARGET);
    let spec = ReleaseBuilder::command(workspace, &target, &commit("bbbbbbb"));
    assert_eq!(spec.class, Class::Agent);
    assert_eq!(spec.hang_limit_s, Some(RELEASE_BUILD_HANG_LIMIT_S));
    assert_eq!(spec.cwd, Path::new("/tmp/update-tree/ignite"));
    assert!(spec.args.iter().any(|a| a == "--release"));
    assert!(spec.args.iter().any(|a| a == "ignite_cli"));
}

#[test]
fn a_failed_release_build_reports_the_end_of_its_output() {
    let home = tempdir("outcome");
    let output = home.join("output.log");
    std::fs::write(&output, "Compiling x\nerror: boom\n").unwrap();
    let result = |exit, hung| RunResult {
        exit,
        output: output.clone(),
        usage: ignite_core::protocol::Usage::default(),
        hung,
    };
    let executable = home.join("ignite");
    assert_eq!(
        ReleaseBuilder::outcome(&result(Some(0), false), executable.clone()).unwrap(),
        executable
    );
    let failed = ReleaseBuilder::outcome(&result(Some(101), false), executable.clone())
        .unwrap_err()
        .to_string();
    assert!(
        failed.contains("exit 101") && failed.contains("error: boom"),
        "{failed}"
    );
    let hung = ReleaseBuilder::outcome(&result(None, true), executable)
        .unwrap_err()
        .to_string();
    assert!(hung.contains("was ended"), "{hung}");
}

#[test]
fn other_release_build_failures_do_not_retry() {
    use ignite_core::fakes::FakeLauncher;
    use ignite_core::protocol::Usage;

    let work = tempdir("no-retry");
    let output = work.join("build.log");
    let workspace = work.join("ignite");
    let commit = commit("bbbbbbb");
    let linker_error = "lld-link: error: undefined symbol: example::release";
    for (windows, exit, hung, diagnostic) in [
        (true, Some(101), false, "error[E0425]: cannot find value"),
        (true, None, true, linker_error),
        (true, None, false, linker_error),
        (false, Some(101), false, linker_error),
    ] {
        fs::write(&output, diagnostic).unwrap();
        let cached = Arc::new(FakeLauncher::default());
        let retry = Arc::new(FakeLauncher::default());
        cached.script(
            &[],
            RunResult {
                exit,
                output: output.clone(),
                usage: Usage::default(),
                hung,
            },
        );
        let builder = ReleaseBuilder {
            tree: TreeBuilder {
                repo: work.clone(),
                work: work.clone(),
            },
            launcher: cached.clone(),
            retry_launcher: windows.then(|| retry.clone() as Arc<dyn Launcher>),
        };

        assert!(builder.build_in_tree(&workspace, &commit).is_err());
        assert_eq!(cached.runs().len(), 1);
        assert!(retry.runs().is_empty());
        assert!(!workspace.join(RETRY_TARGET).exists());
    }
}

fn write_crate_cache(incremental: &Path, name: &str, bytes: usize, age_secs: u64) -> PathBuf {
    let dir = incremental.join(name);
    fs::create_dir_all(&dir).unwrap();
    let data = dir.join("s-1-a-hash");
    fs::write(&data, vec![b'x'; bytes]).unwrap();
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(age_secs);
    File::open(&data).unwrap().set_modified(time).unwrap();
    File::open(&dir).unwrap().set_modified(time).unwrap();
    dir
}

fn make_symlink_dir(target: &Path, link: &Path) {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(target, link).unwrap();
}

#[test]
fn trims_oldest_incremental_caches_above_budget_and_keeps_below_budget() {
    let work = tempdir("trim-budget");
    let workspace = work.join("update-tree").join("ignite");
    let target = workspace.join(CACHED_TARGET);
    let incremental = target.join("release").join("incremental");
    let installed = target
        .join("release")
        .join(format!("ignite{}", std::env::consts::EXE_SUFFIX));
    let rollback = work.join("ignite.previous");
    fs::create_dir_all(&incremental).unwrap();
    fs::write(&installed, b"installed-binary").unwrap();
    fs::write(&rollback, b"rollback-binary").unwrap();

    let oldest = write_crate_cache(&incremental, "crate_old-1", 100, 100);
    let middle = write_crate_cache(&incremental, "crate_mid-2", 100, 200);
    let newest = write_crate_cache(&incremental, "crate_new-3", 100, 300);

    let builder = TreeBuilder {
        repo: work.clone(),
        work: work.clone(),
    };
    let _lock = builder.lock().unwrap();
    let freed = trim_incremental_cache(&target, 200).unwrap();
    assert_eq!(freed, 100);
    assert!(!oldest.exists());
    assert!(middle.exists());
    assert!(newest.exists());
    assert_eq!(fs::read(&installed).unwrap(), b"installed-binary");
    assert_eq!(fs::read(&rollback).unwrap(), b"rollback-binary");

    // A second pass below or at budget leaves the remaining cache untouched.
    let freed_again = trim_incremental_cache(&target, 200).unwrap();
    assert_eq!(freed_again, 0);
    assert!(middle.exists());
    assert!(newest.exists());
    assert_eq!(fs::read(&installed).unwrap(), b"installed-binary");
    assert_eq!(fs::read(&rollback).unwrap(), b"rollback-binary");
}

#[test]
fn keeps_single_newest_incremental_directory_even_above_budget() {
    let work = tempdir("trim-keep-newest");
    let target = work.join("ignite").join(CACHED_TARGET);
    let incremental = target.join("release").join("incremental");
    fs::create_dir_all(&incremental).unwrap();

    let older = write_crate_cache(&incremental, "crate_old-1", 100, 100);
    let newest = write_crate_cache(&incremental, "crate_new-2", 500, 200);

    let freed = trim_incremental_cache(&target, 150).unwrap();
    assert_eq!(freed, 100);
    assert!(!older.exists());
    assert!(newest.exists());
}

#[test]
fn skips_symlinks_pointing_outside_incremental_cache() {
    let work = tempdir("trim-symlink");
    let target = work.join("ignite").join(CACHED_TARGET);
    let incremental = target.join("release").join("incremental");
    let outside = work.join("outside");
    let outside_file = outside.join("keep.bin");
    fs::create_dir_all(&incremental).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(&outside_file, vec![b'z'; 500]).unwrap();

    let link = incremental.join("symlinked-crate-1");
    make_symlink_dir(&outside, &link);
    let old = write_crate_cache(&incremental, "crate_old-1", 100, 100);
    let newest = write_crate_cache(&incremental, "crate_new-2", 100, 200);

    let freed = trim_incremental_cache(&target, 100).unwrap();
    assert_eq!(freed, 100);
    assert!(!old.exists());
    assert!(newest.exists());
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert!(outside_file.exists());
    assert_eq!(fs::read(&outside_file).unwrap().len(), 500);
}

#[test]
fn skips_when_incremental_directory_is_a_symlink() {
    let work = tempdir("trim-symlink-root");
    let target = work.join("ignite").join(CACHED_TARGET);
    let release = target.join("release");
    let outside = work.join("outside-inc");
    fs::create_dir_all(&release).unwrap();
    let old = write_crate_cache(&outside, "crate_old-1", 200, 100);
    let newest = write_crate_cache(&outside, "crate_new-2", 200, 200);
    make_symlink_dir(&outside, &release.join("incremental"));

    let freed = trim_incremental_cache(&target, 100).unwrap();
    assert_eq!(freed, 0);
    assert!(old.exists());
    assert!(newest.exists());
}

#[test]
fn waits_for_release_and_cargo_locks_before_trimming() {
    let work = tempdir("trim-locks");
    let target = work.join("ignite").join(CACHED_TARGET);
    let release = target.join("release");
    let incremental = release.join("incremental");
    fs::create_dir_all(&incremental).unwrap();
    let old = write_crate_cache(&incremental, "crate_old-1", 100, 100);
    let newest = write_crate_cache(&incremental, "crate_new-2", 100, 200);

    let builder = TreeBuilder {
        repo: work.clone(),
        work: work.clone(),
    };
    let held_release_lock = builder.lock().unwrap();
    let cargo_lock_path = release.join(".cargo-build-lock");
    let held_cargo_lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&cargo_lock_path)
        .unwrap();
    held_cargo_lock.lock().unwrap();

    let (done_tx, done_rx) = mpsc::channel();
    let target_for_thread = target.clone();
    let work_for_thread = work.clone();
    let handle = std::thread::spawn(move || {
        let builder = TreeBuilder {
            repo: work_for_thread.clone(),
            work: work_for_thread,
        };
        let _lock = builder.lock().unwrap();
        let freed = trim_incremental_cache(&target_for_thread, 100).unwrap();
        done_tx.send(freed).unwrap();
    });

    assert!(done_rx.recv_timeout(Duration::from_millis(50)).is_err());
    assert!(old.exists());

    drop(held_release_lock);
    assert!(done_rx.recv_timeout(Duration::from_millis(50)).is_err());
    assert!(old.exists());

    drop(held_cargo_lock);
    assert_eq!(done_rx.recv().unwrap(), 100);
    handle.join().unwrap();
    assert!(!old.exists());
    assert!(newest.exists());
}
