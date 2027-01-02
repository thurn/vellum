//! A session whose `ignite start` failed before it leased a tree. The hub claimed its ticket at
//! the launch, so the session holds it although no tree does.

use super::*;
use crate::fixture::until;

/// A container whose `ignite start` failed for `title` before it leased a tree: its remote
/// cannot be fetched. The ticket is in progress for the session, as the launch leaves it.
fn failed_start(cloud: &Cloud, title: &str) -> (TicketId, Container) {
    let (id, code, session) = claimed_at_launch(cloud, title);
    git(
        &session.checkout,
        &["remote", "set-url", "origin", "/nonexistent"],
    );
    let (status, text) = session.ignite(&start_args(&id, &code, &cloud.listener()));
    assert_ne!(status, Some(0), "{text}");
    assert_eq!(cloud.ticket(&id)["status"], "in_progress", "{text}");
    (id, session)
}

fn start_args<'a>(id: &'a TicketId, code: &'a str, listener: &'a str) -> [&'a str; 6] {
    [
        "start",
        id.as_str(),
        "--cloud-code",
        code,
        "--cloud-hub",
        listener,
    ]
}

/// A ticket in progress for the session, as the launch leaves it, and the session's container.
fn claimed_at_launch(cloud: &Cloud, title: &str) -> (TicketId, String, Container) {
    let (id, code) = cloud.reserved(title, SESSION);
    let db = hub::open(&cloud.root.join("hub.db")).unwrap();
    db.execute("DELETE FROM reservations WHERE ticket = ?1", [id.as_str()])
        .unwrap();
    db.execute(
        "UPDATE tickets SET status = 'in_progress', assignee = ?1, session = ?1, machine = ?2
         WHERE id = ?3",
        [SESSION, &format!("cloud-{SESSION}"), id.as_str()],
    )
    .unwrap();
    // A fleet machine that has what a container lacks, so `--needs fleet` can be placed.
    db.execute(
        "INSERT INTO machines (id, name, os, cores, memory_mb, families, version, last_seen)
         VALUES ('m-1', 'alpha', 'macos', 8, 16000, '[]', 'v', '2999-01-01T00:00:00Z')",
        [],
    )
    .unwrap();
    let session = cloud.container("box");
    (id, code, session)
}

#[test]
fn a_session_whose_start_failed_releases_its_ticket_with_what_it_needs() {
    let cloud = Cloud::new("unleased");
    let (id, session) = failed_start(&cloud, "Alpha learns to negate");

    let (status, text) = session.ignite(&["release", "--needs", "fleet", "-m", "No remote here."]);
    assert_eq!(status, Some(0), "{text}");
    let ticket = cloud.ticket(&id);
    assert_eq!(ticket["status"], "open", "{ticket}");
    assert!(ticket.to_string().contains("No remote here."), "{ticket}");
    assert!(
        ticket["labels"]
            .as_array()
            .unwrap()
            .contains(&"needs:fleet".into()),
        "{ticket}"
    );
    assert_eq!(cloud.private_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_session_whose_start_failed_is_blocked_once_then_releases_with_its_message() {
    let cloud = Cloud::new("unleased-turn");
    let (id, code, session) = claimed_at_launch(&cloud, "Alpha learns to square");

    // The remote is reached through a custom `upload-pack` script on the local remote. Its first
    // run, the command's own look for a newer Ignite, succeeds so `start` proceeds. Its second,
    // the daemon's fetch for `start`, says that it was run and waits for the test, so
    // `ignite start` is still running when the turn ends, then fails.
    let first = cloud.root.join("fetched-once");
    let started = cloud.root.join("fetch-started");
    let gate = cloud.root.join("fetch-gate");
    let upload_pack = cloud.root.join("upload-pack");
    std::fs::write(&gate, "").unwrap();
    std::fs::write(
        &upload_pack,
        format!(
            "#!/bin/sh\nif mkdir '{}' 2>/dev/null; then exec git upload-pack \"$@\"; fi\n\
             touch '{}'\nwhile [ -e '{}' ]; do sleep 0.05; done\nexit 1\n",
            first.display(),
            started.display(),
            gate.display()
        ),
    )
    .unwrap();
    make_executable(&upload_pack);
    git(
        &session.checkout,
        &[
            "config",
            "remote.origin.uploadpack",
            upload_pack.to_str().unwrap(),
        ],
    );
    let mut start = crate::bin::ignite_bin()
        .args(start_args(&id, &code, &cloud.listener()))
        .current_dir(&session.checkout)
        .env("IGNITE_HOME", &session.home)
        .env("IGNITE_CLOUD_DIR", &session.cloud_dir)
        .env(CONTAINER_MARKER, "1")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    until(|| started.exists());
    let (status, text) = session.ignite(&["turn-ended", "--session", SESSION]);
    std::fs::remove_file(&gate).unwrap();
    assert!(!start.wait().unwrap().success(), "the start failed");
    assert_eq!(status, Some(0), "{text}");
    assert!(text.starts_with("pass"), "{text}");
    assert!(text.contains("`ignite start` is still running"), "{text}");

    let (status, text) = session.ignite(&["turn-ended", "--session", SESSION]);
    assert_eq!(status, Some(0), "{text}");
    assert!(text.starts_with("block"), "{text}");
    assert!(text.contains(id.as_str()), "{text}");
    assert_eq!(cloud.ticket(&id)["status"], "in_progress");

    let (status, text) = session.ignite(&[
        "turn-ended",
        "--session",
        SESSION,
        "--again",
        "--note",
        "The start failed on the remote.",
    ]);
    assert_eq!(status, Some(0), "{text}");
    assert!(text.starts_with("released"), "{text}");
    let ticket = cloud.ticket(&id);
    assert_eq!(ticket["status"], "open", "{ticket}");
    assert!(
        ticket
            .to_string()
            .contains("The start failed on the remote."),
        "{ticket}"
    );
}
