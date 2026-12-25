//! A nightly exploration whose hub fails a request for a while goes on.

use super::*;
use crate::cloud::tests::cloud_hub;
use crate::hubclient::tests::FakeHttpHub;
use ignite_core::explore::Completion;
use ignite_core::ids::CheckName;
use ignite_core::protocol::cloud::MAX_CLOUD_BODY;
use ignite_core::protocol::hub::ExplorationFind;
use ignite_core::traits::Hub as _;

/// A hub that cannot commit a request for a while answers it 500 or 503. The cloud session
/// asks again, so the command goes on to its next batch and still counts the finished ones.
#[test]
fn a_nightly_audit_asks_again_after_the_hub_answers_500_and_keeps_its_batches() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 2);
    let (mut verb, lease, pin) = nightly(&f, &trees);
    Arc::get_mut(&mut verb.idle).unwrap().settings.shared_cores = 1;

    // The FakeHub only holds the script here; the fake listener answers from it.
    let script = FakeHub::default();
    script_jobs(&script, &pin, f.clock.now(), 10..=11, 2700);
    let failed = || (500, r#"{"error": "filing did not commit"}"#.to_owned());
    let reply_to = move |_: &str, url: &str, body: &str| {
        assert_eq!(url, "/cloud/v1/audit-work");
        let request: AuditRequest = serde_json::from_str(body).unwrap();
        let reply = script.audit_work(&request).unwrap();
        (200, serde_json::to_string(&reply).unwrap())
    };
    let asked = AtomicUsize::new(0);
    // The first batch and its report succeed; then the next request fails twice.
    let http =
        FakeHttpHub::start(
            move |method, url, body| match asked.fetch_add(1, Ordering::SeqCst) {
                2 | 3 => failed(),
                _ => reply_to(method, url, body),
            },
        );
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.hub = Arc::new(cloud_hub(http.port));
    ctx.launcher = Arc::new(AdvancingSlices {
        clock: f.clock.clone(),
        outputs: verb.idle.settings.outputs.clone(),
        slice_s: 60.0,
        pin,
        next_batch: AtomicUsize::new(0),
        in_activity: AtomicBool::new(true),
    });

    let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.starts_with("Finished:") && reply.text.contains("2 batches with a result"),
        "{}",
        reply.text
    );
    // Two batches, their two reports, two refused requests and the one that found no more.
    assert_eq!(http.seen.lock().unwrap().len(), 7);
}

/// A batch's result can be larger than the hub reads. It is cut to fit, and a result the hub
/// refuses anyway is dropped, so that the next audit request is served.
#[test]
fn an_oversized_result_reaches_the_hub_and_a_refused_one_blocks_nothing() {
    let f = Fixture::new();
    let limit = usize::try_from(MAX_CLOUD_BODY).unwrap();
    let find = ExplorationFind {
        check: CheckName::new("seeds:1").unwrap(),
        machine: f.ctx.machine.clone(),
        host: "cloud".to_owned(),
        commit: Commit::new("1111111111111111111111111111111111111111").unwrap(),
        replay: "ignite test seeds:1".to_owned(),
        output: format!("assertion failed\n{}\nlast line", "é\u{1b}".repeat(500)),
        recheck: None,
    };
    let done = Completion {
        id: 7,
        cpu_s: 20.0,
        outcome: Some(Outcome::Fail),
        finds: vec![find; 4419],
        report: None,
        stopped: false,
    };
    assert!(serde_json::to_vec(&done).unwrap().len() > limit);
    let http = FakeHttpHub::start(move |_, _, body| {
        if body.len() > limit {
            return (
                413,
                r#"{"error": "the request body is too large"}"#.to_owned(),
            );
        }
        let reply = serde_json::to_string(&AuditReply::default()).unwrap();
        (200, reply)
    });
    let idle = f.idle();
    let mut ctx = f.ctx.clone();
    ctx.hub = Arc::new(cloud_hub(http.port));

    idle.update(|state| state.pending_audit = Some(done.clone()))
        .unwrap();
    idle.flush_audit(&ctx).unwrap();
    assert!(idle.state().pending_audit.is_none());
    ctx.hub.audit_work(&AuditRequest::Status).unwrap();
    let sent = http.seen.lock().unwrap()[0].body.clone();
    let AuditRequest::Finish(sent) = serde_json::from_str(&sent).unwrap() else {
        panic!("the result was not sent");
    };
    assert_eq!(sent.finds.len(), 4419);
    let output = &sent.finds[0].output;
    assert!(output.starts_with("assertion failed") && output.ends_with("last line"));

    let refusing = FakeHttpHub::start(|_, _, _| (413, r#"{"error": "too large"}"#.to_owned()));
    ctx.hub = Arc::new(cloud_hub(refusing.port));
    idle.update(|state| state.pending_audit = Some(done))
        .unwrap();
    idle.flush_audit(&ctx).unwrap();
    assert!(idle.state().pending_audit.is_none());
}
