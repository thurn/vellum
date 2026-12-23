//! What a cloud command does when the command that served its daemon dies.

use ignite_core::ids::Handle;

use super::*;

fn request() -> Request {
    Request {
        verb: "test".to_owned(),
        args: vec!["unit:*".to_owned()],
        cwd: PathBuf::from("/checkout"),
        session: None,
        wait_s: 10,
        pid: None,
    }
}

fn not_admitted(handle: Option<&str>) -> Reply {
    Reply {
        json: Some(serde_json::json!({ "not_admitted": true })),
        handle: handle.map(|handle| Handle::new(handle).unwrap()),
        ..Reply::text(Exit::Unreachable, "refused")
    }
}

/// Sends [`request`] to daemons that give `replies` in turn: what was asked of each, and the
/// final reply.
fn sent(replies: Vec<Reply>) -> (Vec<String>, Reply) {
    let mut replies = replies.into_iter();
    let mut asked = Vec::new();
    let reply = until_admitted(
        &request(),
        |request| {
            asked.push(format!("{} {}", request.verb, request.args.join(" ")));
            replies.next().expect("no more daemons were asked")
        },
        |_| {},
    );
    (asked, reply)
}

#[test]
fn a_command_waits_for_a_daemon_that_serves_nobody_else_and_is_then_sent_unchanged() {
    let passed = Reply::text(Exit::Success, "passed");
    let (asked, reply) = sent(vec![not_admitted(None), not_admitted(None), passed.clone()]);
    assert_eq!(asked, ["test unit:*"; 3]);
    assert_eq!(reply, passed);
}

#[test]
fn a_verb_that_died_with_its_daemon_is_sent_again() {
    let handle = Handle::new("T-4").unwrap();
    let lost = ignite_daemon::handles::incomplete("test", &handle, "it cannot be run again");
    let passed = Reply::text(Exit::Success, "passed");
    let (asked, reply) = sent(vec![not_admitted(Some("T-4")), lost, passed.clone()]);
    assert_eq!(asked, ["test unit:*", "wait T-4", "test unit:*"]);
    assert_eq!(reply, passed);
}

#[test]
fn a_verb_that_outlived_its_daemon_is_waited_for_and_not_sent_again() {
    let failed = Reply::text(Exit::CheckFailed, "the gate's verdict");
    let (asked, reply) = sent(vec![not_admitted(Some("C-4")), failed.clone()]);
    assert_eq!(asked, ["test unit:*", "wait C-4"]);
    assert_eq!(reply, failed);
}

#[test]
fn a_command_that_no_daemon_ever_admits_gives_up() {
    let mut paused = Duration::ZERO;
    let reply = until_admitted(&request(), |_| not_admitted(None), |pause| paused += pause);
    assert_eq!(reply.exit, Exit::Unreachable);
    assert!(paused >= ADMIT_FOR && paused < ADMIT_FOR + MAX_PAUSE);
}
