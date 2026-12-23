//! What a command's systemd scope does: a supervised command that reaches its memory limit is
//! ended alone, with a result that says why, and one that reaches its hang limit leaves no
//! process. A scope needs systemd's user manager, so in a container these tests check nothing.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ignite_core::protocol::Class;
use ignite_core::traits::{CommandSpec, Launcher, RunResult};
use ignite_daemon::clid::start::TURN_VARIABLE;
use ignite_daemon::supervise::MEMORY_LIMIT_MB;

use super::bin::supervisor;

/// Fills memory from a session of its own, as cargo-nextest gives each test a process group of
/// its own, so ending the command's group would miss it. `tail` keeps the last line it read, and
/// `/dev/zero` never ends a line.
const HOG: &str = "setsid sleep 86400 & echo $! > sleeper; \
                   setsid tail /dev/zero & wait $!; echo hog ended; exit 3";

fn has_user_manager() -> bool {
    Command::new("systemctl")
        .args(["--user", "show-environment"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn scratch(name: &str) -> PathBuf {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-memory-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(root: &Path, script: &str, env: &[(&str, &str)]) -> RunResult {
    run_limited(root, script, env, None)
}

fn run_limited(
    root: &Path,
    script: &str,
    env: &[(&str, &str)],
    hang_limit_s: Option<u64>,
) -> RunResult {
    supervisor(root).run(&CommandSpec {
        args: ["/bin/sh", "-c", script].map(str::to_owned).to_vec(),
        cwd: root.to_path_buf(),
        env: env
            .iter()
            .map(|&(name, value)| (name.to_owned(), value.to_owned()))
            .collect(),
        class: Class::Agent,
        cores: 1,
        resources: Vec::new(),
        grows: false,
        tree: None,
        ticket: None,
        hang_limit_s,
        reserve: None,
    })
}

fn sleeper(root: &Path) -> String {
    let pid = fs::read_to_string(root.join("sleeper")).unwrap();
    pid.trim().to_owned()
}

#[test]
fn a_command_that_exhausts_its_memory_limit_is_ended_alone_and_says_why() {
    if !has_user_manager() {
        return;
    }
    let root = scratch("whole");
    // The other command starts first and ends after the first one was ended.
    let result = std::thread::scope(|scope| {
        let other = scope.spawn(|| {
            let wait = "until [ -e gone ]; do sleep 0.1; done; exit 5";
            run(&root, wait, &[(MEMORY_LIMIT_MB, "64")])
        });
        let result = run(&root, HOG, &[(MEMORY_LIMIT_MB, "64")]);
        fs::write(root.join("gone"), "").unwrap();
        assert_eq!(other.join().unwrap().exit, Some(5));
        result
    });

    assert_eq!(result.exit, None);
    let output = fs::read_to_string(&result.output).unwrap();
    assert!(!output.contains("hog ended"), "{output}");
    assert!(output.contains("ignite: out of memory: "), "{output}");
    assert!(output.contains("its limit of 64 MB"), "{output}");
    let sleeper = Path::new("/proc").join(sleeper(&root)).join("cmdline");
    assert!(
        fs::read(sleeper).unwrap_or_default().is_empty(),
        "a process outside the command's group survived"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_workers_turn_goes_on_when_one_of_its_commands_runs_out_of_memory() {
    if !has_user_manager() {
        return;
    }
    let root = scratch("turn");
    let env = [(MEMORY_LIMIT_MB, "64"), (TURN_VARIABLE, "cli-test:1")];
    let result = run(&root, HOG, &env);
    let _ = Command::new("kill").arg(sleeper(&root)).status();

    let output = fs::read_to_string(&result.output).unwrap();
    assert_eq!(result.exit, Some(3), "{output}");
    assert!(output.contains("hog ended"), "{output}");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_command_ended_at_its_hang_limit_leaves_no_process_outside_its_group() {
    if !has_user_manager() {
        return;
    }
    let root = scratch("hung");
    let script = "setsid sleep 86400 & echo $! > sleeper; exec sleep 86400";
    let result = run_limited(&root, script, &[], Some(1));

    assert!(result.hung);
    let sleeper = Path::new("/proc").join(sleeper(&root)).join("cmdline");
    assert!(
        fs::read(sleeper).unwrap_or_default().is_empty(),
        "a process outside the command's group survived"
    );
    fs::remove_dir_all(&root).unwrap();
}
