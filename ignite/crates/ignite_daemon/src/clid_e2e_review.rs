//! A reviewer that a worker runs as a child process. It inherits the worker's session variable,
//! so its own `Stop` hook reports its turn ends under the worker's name.

use ignite_core::config::Os;
use ignite_core::protocol::client::Request;
use serde_json::json;

use super::*;
use crate::dispatchd::{HeadlessDispatch, Setup, TurnEndedVerb};
use crate::server::Verb as _;

/// A Codex turn that says `text` and ends cleanly, waiting at its gate first when `gated`.
fn codex_turn(text: &str, gated: bool) -> Vec<Step> {
    let mut steps = vec![Step::Emit(
        json!({"type": "thread.started", "thread_id": "thread-review"}),
    )];
    if gated {
        steps.push(Step::Wait);
    }
    steps.push(Step::Emit(json!({
        "type": "item.completed",
        "item": {"id": "item_0", "type": "agent_message", "text": text},
    })));
    steps.push(Step::Emit(json!({
        "type": "turn.completed",
        "usage": {"input_tokens": 1, "cached_input_tokens": 0, "output_tokens": 1},
    })));
    steps
}

/// A Codex worker once lost its ticket in the middle of its turn, because the Claude reviewer it
/// had started stopped twice and the second stop released the worker's ticket. Now neither stop
/// counts, and the worker's own two unfinished turns still get the block text and the release.
#[test]
fn cli_e2e_a_review_that_stops_twice_neither_releases_nor_counts_against_a_codex_worker() {
    let rig = Rig::new("review");
    rig.script(1, &codex_turn("The review is done.", true));
    rig.script(2, &codex_turn("Still unfinished.", false));
    let session = rig.begin_on("fake", "fake-model");
    rig.wait_started(1);

    let dispatch = Arc::new(HeadlessDispatch::new(
        Pool::new(Rig::open(&rig.home)),
        rig.host.clone(),
        Setup {
            os: Os::Macos,
            families: Vec::new(),
        },
    ));
    let hook = TurnEndedVerb::new(dispatch, "local".to_owned());
    let note = ["--note", "You asked for a read-only review."];
    for again in [&[][..], &["--again"][..]] {
        let args = [&["--session", session.as_str()][..], again, &note[..]].concat();
        let reply = hook.run(&rig.ctx, &turn_ended(&args));
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(reply.text.starts_with("pass "), "{}", reply.text);
    }
    assert_eq!(rig.releases(), []);
    assert!(lock(&rig.host.holders).contains_key(&session));

    // The worker's first unfinished end is still its first: it gets the block text.
    rig.open_gate(1);
    rig.wait_turn(&session, 1);
    rig.daemon.step().unwrap();
    rig.wait_turn(&session, 2);
    assert_eq!(rig.prompt(2), block_text(&TicketId::new(TICKET).unwrap()));
    assert_eq!(rig.releases(), []);

    rig.daemon.step().unwrap();
    let releases = rig.releases();
    assert_eq!(releases.len(), 1, "{releases:?}");
    assert!(releases[0].1.contains("Still unfinished."), "{releases:?}");
    assert_eq!(rig.ends(), [TurnEnd::Clean, TurnEnd::Clean]);
}

/// The request that the `Stop` hook's `ignite turn-ended <args>` sends.
fn turn_ended(args: &[&str]) -> Request {
    Request {
        verb: "turn-ended".to_owned(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        cwd: PathBuf::from("/repo"),
        session: None,
        wait_s: 0,
        pid: None,
    }
}
