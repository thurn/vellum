//! A nightly exploration whose hub fails a request for a while goes on.

use super::*;
use crate::cloud::tests::cloud_hub;
use crate::hubclient::tests::FakeHttpHub;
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
