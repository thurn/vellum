//! Nightly exploration batching for families with `grows = true`.

use super::super::{Exit, Fixture, request};
use super::{NothingToBuild, TreeFixture};
use crate::idle::AuditVerb;
use crate::server::Verb;
use ignite_core::explore::{Assignment, AuditReply, Lane};
use ignite_core::ids::TicketId;
use ignite_core::manifest::Manifest;
use ignite_core::protocol::Usage;
use ignite_core::traits::{Clock as _, CommandSpec, Launcher, RunResult};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const GROWING_EXPLORE: &str = r#"
[family.seeds]
stage = "nightly"
kind = "exploration"
adapter = "jsonl"
platforms = "any"
grows = true
list = "echo list"
next = "seeds next"
run = "seeds run {checks}"
inputs = ["src/**"]
"#;

#[derive(Default)]
struct RecordingRuns {
    next_output: PathBuf,
    runs: Mutex<Vec<(u32, bool, Vec<String>)>>,
}

impl Launcher for RecordingRuns {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) != Some("run") {
            return RunResult {
                exit: Some(0),
                output: self.next_output.clone(),
                usage: Usage {
                    cpu_s: 1.0,
                    ..Usage::default()
                },
                hung: false,
            };
        }
        let checks: Vec<String> = spec.args[2..].to_vec();
        self.runs
            .lock()
            .unwrap()
            .push((spec.cores, spec.grows, checks.clone()));
        let (_, file) = spec
            .env
            .iter()
            .find(|(k, _)| k == "IGNITE_RESULTS")
            .unwrap();
        let lines: Vec<String> = checks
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

fn run_growing_batch(cores: u32, shared_cores: u32, check_count: usize) -> Vec<(u32, bool, usize)> {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let tip = trees.tip();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));
    let lines: Vec<String> = (0..check_count)
        .map(|i| format!(r#"{{"check": "seeds:s{i}", "inputs": ["src/**"]}}"#))
        .collect();
    let next_output = f.dir.join("next.jsonl");
    std::fs::write(&next_output, lines.join("\n")).unwrap();
    let recorder = Arc::new(RecordingRuns {
        next_output,
        runs: Mutex::default(),
    });
    let mut ctx = f.ctx.clone();
    ctx.launcher = recorder.clone();
    ctx.tree = Some(lease.tree.clone());

    let manifest = Manifest::from_files(&[(
        PathBuf::from("checks/seeds.toml"),
        GROWING_EXPLORE.to_owned(),
    )])
    .unwrap();
    let mut idle = f.idle();
    idle.settings.manifest = manifest.into();
    idle.settings.cores = cores;
    idle.settings.shared_cores = shared_cores;
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);

    f.hub.script_audit_work(AuditReply {
        assigned: Some(Assignment {
            id: 1,
            commit: tip,
            lane: Lane::Ui,
            family: "seeds".to_owned(),
            omitted: None,
            ticket: Some(TicketId::new("T.1").unwrap()),
            max_cpu_s: Some(1800),
            expires: Some(f.clock.now().plus_seconds(3600.0)),
            matrix: None,
        }),
        ..AuditReply::default()
    });
    f.hub.script_audit_work(AuditReply::default());

    let reply = AuditVerb {
        idle: Arc::new(idle),
    }
    .run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);

    let mut runs: Vec<_> = recorder
        .runs
        .lock()
        .unwrap()
        .iter()
        .map(|(c, g, checks)| (*c, *g, checks.len()))
        .collect();
    runs.sort_unstable();
    runs
}

#[test]
fn a_growing_nightly_family_runs_one_command_when_max_per_command_covers_parallel() {
    // Host like jarvis: 9 shared cores, max_per_command = 6, parallel = 4.
    let runs = run_growing_batch(6, 9, 144);
    assert_eq!(runs, vec![(4, true, 144)]);
}

#[test]
fn a_growing_nightly_family_splits_only_as_far_as_max_per_command_requires() {
    // Host like multivac (max_per_command = 3, shared = 5) or cloud (2, 4): 2 commands of 2 cores.
    assert_eq!(
        run_growing_batch(3, 5, 144),
        vec![(2, true, 72), (2, true, 72)]
    );
    assert_eq!(
        run_growing_batch(2, 4, 144),
        vec![(2, true, 72), (2, true, 72)]
    );
}

#[test]
fn a_nightly_assignment_that_expires_before_next_ends_cleanly_with_summary() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let tip = trees.tip();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));
    let recorder = Arc::new(RecordingRuns::default());
    let mut ctx = f.ctx.clone();
    ctx.launcher = recorder;
    ctx.tree = Some(lease.tree.clone());

    let manifest = Manifest::from_files(&[(
        PathBuf::from("checks/seeds.toml"),
        GROWING_EXPLORE.to_owned(),
    )])
    .unwrap();
    let mut idle = f.idle();
    idle.settings.manifest = manifest.into();
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);

    f.hub.script_audit_work(AuditReply {
        assigned: Some(Assignment {
            id: 1,
            commit: tip,
            lane: Lane::Ui,
            family: "seeds".to_owned(),
            omitted: None,
            ticket: Some(TicketId::new("T.1").unwrap()),
            max_cpu_s: Some(1800),
            expires: Some(f.clock.now()),
            matrix: None,
        }),
        ..AuditReply::default()
    });
    f.hub.script_audit_work(AuditReply::default());

    let reply = AuditVerb {
        idle: Arc::new(idle),
    }
    .run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("Finished: nothing is left of this allocation"),
        "expected clean finish summary, got: {}",
        reply.text
    );
    assert!(
        !reply.text.contains("exited with None"),
        "must not abort with missing-exit error: {}",
        reply.text
    );
}

const SHARED_RESOURCE_EXPLORE: &str = r#"
[family.seeds]
stage = "nightly"
kind = "exploration"
adapter = "jsonl"
platforms = "any"
resources = ["engine"]
cores = 2
list = "echo list"
next = "seeds next"
run = "seeds run {checks}"
inputs = ["src/**"]
"#;

fn run_manifest_batch(
    manifest_toml: &str,
    cores: u32,
    shared_cores: u32,
    check_count: usize,
) -> Vec<(u32, bool, usize)> {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let tip = trees.tip();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));
    let lines: Vec<String> = (0..check_count)
        .map(|i| format!(r#"{{"check": "seeds:s{i}", "inputs": ["src/**"]}}"#))
        .collect();
    let next_output = f.dir.join("next.jsonl");
    std::fs::write(&next_output, lines.join("\n")).unwrap();
    let recorder = Arc::new(RecordingRuns {
        next_output,
        runs: Mutex::default(),
    });
    let mut ctx = f.ctx.clone();
    ctx.launcher = recorder.clone();
    ctx.tree = Some(lease.tree.clone());

    let manifest =
        Manifest::from_files(&[(PathBuf::from("checks/seeds.toml"), manifest_toml.to_owned())])
            .unwrap();
    let mut idle = f.idle();
    idle.settings.manifest = manifest.into();
    idle.settings.cores = cores;
    idle.settings.shared_cores = shared_cores;
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);

    f.hub.script_audit_work(AuditReply {
        assigned: Some(Assignment {
            id: 1,
            commit: tip,
            lane: Lane::Ui,
            family: "seeds".to_owned(),
            omitted: None,
            ticket: Some(TicketId::new("T.1").unwrap()),
            max_cpu_s: Some(1800),
            expires: Some(f.clock.now().plus_seconds(3600.0)),
            matrix: None,
        }),
        ..AuditReply::default()
    });
    f.hub.script_audit_work(AuditReply::default());

    let reply = AuditVerb {
        idle: Arc::new(idle),
    }
    .run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);

    let mut runs: Vec<_> = recorder
        .runs
        .lock()
        .unwrap()
        .iter()
        .map(|(c, g, checks)| (*c, *g, checks.len()))
        .collect();
    runs.sort_unstable();
    runs
}

#[test]
fn a_shared_resource_nightly_family_runs_one_command_with_its_declared_cores() {
    // Host like jarvis: 9 shared cores, max_per_command = 6, family declares cores = 2.
    assert_eq!(
        run_manifest_batch(SHARED_RESOURCE_EXPLORE, 6, 9, 128),
        vec![(2, false, 128)]
    );
    // Single-core host or single leftover check caps the grant to 1 core.
    assert_eq!(
        run_manifest_batch(SHARED_RESOURCE_EXPLORE, 1, 4, 40),
        vec![(1, false, 40)]
    );
    assert_eq!(
        run_manifest_batch(SHARED_RESOURCE_EXPLORE, 6, 9, 1),
        vec![(1, false, 1)]
    );
}

/// A launcher whose `next` is killed at its time limit, recording that limit.
#[derive(Default)]
struct KilledNext {
    limit_s: Mutex<Option<u64>>,
}

impl Launcher for KilledNext {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        *self.limit_s.lock().unwrap() = spec.hang_limit_s;
        RunResult {
            exit: Some(143),
            output: PathBuf::from("next.log"),
            usage: Usage {
                cpu_s: 1.0,
                ..Usage::default()
            },
            hung: true,
        }
    }
}

fn nightly_with_killed_next(max_cpu_s: u32) -> (ignite_core::protocol::client::Reply, Option<u64>) {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let tip = trees.tip();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));
    let launcher = Arc::new(KilledNext::default());
    let mut ctx = f.ctx.clone();
    ctx.launcher = launcher.clone();
    ctx.tree = Some(lease.tree.clone());

    let manifest = Manifest::from_files(&[(
        PathBuf::from("checks/seeds.toml"),
        GROWING_EXPLORE.to_owned(),
    )])
    .unwrap();
    let mut idle = f.idle();
    idle.settings.manifest = manifest.into();
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);

    f.hub.script_audit_work(AuditReply {
        assigned: Some(Assignment {
            id: 1,
            commit: tip,
            lane: Lane::Differential,
            family: "seeds".to_owned(),
            omitted: None,
            ticket: Some(TicketId::new("T.1").unwrap()),
            max_cpu_s: Some(max_cpu_s),
            expires: Some(f.clock.now().plus_seconds(3600.0)),
            matrix: None,
        }),
        ..AuditReply::default()
    });
    f.hub.script_audit_work(AuditReply::default());

    let reply = AuditVerb {
        idle: Arc::new(idle),
    }
    .run(&ctx, &request("audit", &["--nightly", "T.1"]));
    let limit_s = *launcher.limit_s.lock().unwrap();
    (reply, limit_s)
}

#[test]
fn a_nightly_audit_whose_allowance_cuts_next_finishes_with_its_totals() {
    let (reply, limit_s) = nightly_with_killed_next(30);
    assert!(limit_s.is_some_and(|s| s <= 30), "{limit_s:?}");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("Finished: allowance spent. 0 batches")
            && reply.text.contains("1 CPU seconds charged total"),
        "{}",
        reply.text
    );
}

#[test]
fn a_next_that_hangs_with_allowance_left_fails_the_nightly_audit() {
    let (reply, limit_s) = nightly_with_killed_next(100_000);
    assert_ne!(reply.exit, Exit::Success, "{limit_s:?} {}", reply.text);
    assert!(
        reply.text.contains("`next` exited with Some(143)"),
        "{}",
        reply.text
    );
}
