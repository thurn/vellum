//! Processes a cloud worker starts. A nested Claude reviewer runs the repository's
//! `Stop` hook too, which finds the worker's session in the container's session file.

use super::*;

/// `ignite start` run by the Claude Code process whose transcript ID is `transcript`.
fn start_as(session: &Container, transcript: &str, args: &[&str]) {
    let mut command = crate::bin::ignite_bin();
    command.env("CLAUDE_CODE_SESSION_ID", transcript);
    let (status, out, err) = session.split(command, args);
    assert_eq!(status, Some(0), "{out}{err}");
}

/// The first word that `turn-ended` answers a stop of the process with `transcript`.
fn stop(session: &Container, transcript: &str, more: &[&str]) -> String {
    let args = ["turn-ended", "--session", SESSION, "--transcript"];
    let (status, text) = session.ignite(&[&args[..], &[transcript], more].concat());
    assert_eq!(status, Some(0), "{text}");
    text.split_whitespace().next().unwrap_or("").to_owned()
}

#[test]
fn a_nested_claudes_stops_leave_a_cloud_workers_ticket_alone() {
    let cloud = Cloud::new("nested");
    let (id, code) = cloud.reserved("Alpha learns to cube", SESSION);
    let session = cloud.container("box");
    let listener = cloud.listener();
    let start = [
        "start",
        id.as_str(),
        "--cloud-code",
        &code,
        "--cloud-hub",
        &listener,
    ];
    start_as(&session, "worker", &start);
    assert_eq!(stop(&session, "reviewer", &[]), "pass");
    assert_eq!(stop(&session, "reviewer", &["--again"]), "pass");
    assert_eq!(cloud.ticket(&id)["status"], "in_progress");
    assert_eq!(stop(&session, "worker", &[]), "block");

    // The worker was resumed under another ID, and started its ticket again.
    start_as(&session, "worker-resumed", &start);
    assert_eq!(stop(&session, "worker", &["--again"]), "pass");
    assert_eq!(cloud.ticket(&id)["status"], "in_progress");
    assert_eq!(stop(&session, "worker-resumed", &[]), "block");
    assert_eq!(stop(&session, "worker-resumed", &["--again"]), "released");
    assert_eq!(cloud.ticket(&id)["status"], "open");
}

#[cfg(unix)]
#[test]
fn a_nested_test_cannot_wait_for_its_enclosing_cargo_run() {
    let cloud = Cloud::new("nested-run");
    let (id, code) = cloud.reserved("Alpha checks its sums", SESSION);
    let session = cloud.container("box");
    start_as(
        &session,
        "worker",
        &[
            "start",
            id.as_str(),
            "--cloud-code",
            &code,
            "--cloud-hub",
            &cloud.listener(),
        ],
    );

    // The shell holds the writer lock even after Cargo exits. Invoke the real client
    // from a subdirectory and let its exit status become the shell's.
    let (status, text) = session.ignite(&[
        "run",
        "--",
        "sh",
        "-ec",
        r#"cargo check --help >/dev/null; cd crates/alpha; "$1" test core:"#,
        "sh",
        crate::bin::ignite_path().to_str().unwrap(),
    ]);
    assert_eq!(status, Some(2), "{text}");
    assert!(text.contains("exit 3"), "{text}");
    assert!(
        text.contains("Cargo output lock held by the enclosing `ignite run`"),
        "{text}"
    );
    assert!(text.contains("run `ignite test core:` directly"), "{text}");

    let (status, text) = session.ignite(&["test", "core:"]);
    assert_eq!(status, Some(0), "{text}");
}
