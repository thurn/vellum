//! Nightly audit in-progress step evidence and continuation past the wall-clock boundary.

use super::super::{Exit, Fixture, request};
use super::{NothingToBuild, TreeFixture};
use crate::server::Verb;
use crate::steps::{Kind, Steps, Work};
use ignite_core::explore::{Assignment, AuditReply, AuditRequest, Lane};
use ignite_core::fakes::{FakeClock, FakeHub};
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::{Outcome, Usage};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock as _, CommandSpec, Launcher, RunResult};
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct AdvancingSlices {
    clock: Arc<FakeClock>,
    outputs: PathBuf,
    slice_s: f64,
    next_batch: AtomicUsize,
    in_activity: AtomicBool,
}

impl Launcher for AdvancingSlices {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) != Some("run") {
            let batch = self.next_batch.fetch_add(1, Ordering::SeqCst);
            std::fs::create_dir_all(&self.outputs).unwrap();
            let path = self.outputs.join(format!("next-{batch}.jsonl"));
            let lines: Vec<String> = (0..8)
                .map(|i| format!(r#"{{"check": "seeds:b{batch}_s{i}", "inputs": ["src/**"]}}"#))
                .collect();
            std::fs::write(&path, lines.join("\n")).unwrap();
            return RunResult {
                exit: Some(0),
                output: path,
                usage: Usage::default(),
                hung: false,
            };
        }
        if crate::steps::current().is_none() {
            self.in_activity.store(false, Ordering::SeqCst);
        }
        self.clock.advance(self.slice_s);
        let checks = &spec.args[2..];
        let (_, file) = spec
            .env
            .iter()
            .find(|(k, _)| k == "IGNITE_RESULTS")
            .unwrap();
        let lines: Vec<_> = checks
            .iter()
            .map(|name| format!(r#"{{"check": "{name}", "outcome": "pass"}}"#))
            .collect();
        std::fs::write(file, lines.join("\n")).unwrap();
        RunResult {
            exit: Some(0),
            output: PathBuf::from("ok.log"),
            usage: Usage {
                cpu_s: checks.len() as f64,
                ..Usage::default()
            },
            hung: false,
        }
    }
}

fn script_nightly_jobs(hub: &FakeHub, tip: &Commit, start: Timestamp, ids: RangeInclusive<i64>) {
    for id in ids {
        hub.script_audit_work(AuditReply {
            assigned: Some(Assignment {
                id,
                commit: tip.clone(),
                lane: Lane::Ui,
                family: "seeds".to_owned(),
                omitted: None,
                ticket: Some(TicketId::new("T.1").unwrap()),
                max_cpu_s: Some(1800),
                expires: Some(start.plus_seconds(4.0 * 3600.0)),
                matrix: None,
            }),
            ..AuditReply::default()
        });
        hub.script_audit_work(AuditReply::default());
    }
}

#[test]
fn a_nightly_audit_reports_slice_progress_and_continues_after_the_wall_limit() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let tip = trees.tip();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));
    let mut idle = f.idle();
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);
    idle.settings.shared_cores = 2;

    let launcher = Arc::new(AdvancingSlices {
        clock: f.clock.clone(),
        outputs: idle.settings.outputs.clone(),
        slice_s: 5.0 * 60.0,
        next_batch: AtomicUsize::new(0),
        in_activity: AtomicBool::new(true),
    });
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = launcher.clone();

    let start = f.clock.now();
    script_nightly_jobs(&f.hub, &tip, start, 10..=12);

    let steps = Steps::new(f.clock.clone());
    let activity = steps.begin(Kind::Verb("audit".to_owned()), Work::default());
    let observed = activity.subscribe();
    let verb = crate::idle::AuditVerb {
        idle: Arc::new(idle),
    };
    let req = request("audit", &["--nightly", "T.1"]);

    let reply = {
        let _entered = activity.enter();
        verb.run(&ctx, &req)
    };
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .starts_with("Unfinished: 2 batches with a result")
            && reply.text.contains("ignite audit --nightly T.1"),
        "{}",
        reply.text
    );
    assert!(launcher.in_activity.load(Ordering::SeqCst));

    let seen: Vec<String> = observed.try_iter().collect();
    for needle in [
        "batch 1 of seeds starting",
        "batch 2 of seeds starting",
        "checks finished",
        "batch 2 of seeds: passed",
    ] {
        assert!(
            seen.iter().any(|step| step.contains(needle)),
            "missing `{needle}` in {seen:?}"
        );
    }
    let (_, last_at) = activity.timing().1.expect("audit recorded a step");
    assert!(last_at.seconds_since(start) >= 75.0 * 60.0);

    // Continuation: a second invocation picks up the remaining scripted batch and finishes.
    let continuation = {
        let _entered = activity.enter();
        verb.run(&ctx, &req)
    };
    assert_eq!(continuation.exit, Exit::Success, "{}", continuation.text);
    assert!(
        continuation
            .text
            .starts_with("Finished: nothing is left of this allocation. 1 batches with a result"),
        "{}",
        continuation.text
    );
    let finished: Vec<_> = f
        .hub
        .audit_work_requests()
        .into_iter()
        .filter_map(|request| match request {
            AuditRequest::Finish(done) => Some(done),
            _ => None,
        })
        .collect();
    assert_eq!(finished.len(), 3);
    assert!(
        finished
            .iter()
            .all(|done| done.outcome == Some(Outcome::Pass))
    );
}
