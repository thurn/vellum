//! Nightly audit progress and continuation after timeouts and the wall-clock limit.

use super::super::{Exit, Fixture, request};
use super::{NothingToBuild, TreeFixture};
use crate::idle::AuditVerb;
use crate::server::Verb;
use crate::steps::{Kind, Steps, Work};
use crate::trees::TreeLease;
use crate::trees::tests::git;
use ignite_core::explore::{Assignment, AuditReply, AuditRequest, Lane};
use ignite_core::fakes::{FakeClock, FakeHub};
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::Recheck;
use ignite_core::protocol::{Outcome, Usage};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock as _, CommandSpec, Launcher, RunResult};
use ignite_git::refs;
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

struct AdvancingSlices {
    clock: Arc<FakeClock>,
    outputs: PathBuf,
    slice_s: f64,
    pin: Commit,
    next_batch: AtomicUsize,
    in_activity: AtomicBool,
}

impl Launcher for AdvancingSlices {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) != Some("run") {
            assert_eq!(refs::head(&spec.cwd).unwrap(), self.pin);
            assert_eq!(refs::branch(&spec.cwd).unwrap(), None);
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
                wall_s: self.slice_s,
                cpu_s: checks.len() as f64,
                ..Usage::default()
            },
            hung: false,
        }
    }
}

fn script_jobs(hub: &FakeHub, tip: &Commit, at: Timestamp, ids: RangeInclusive<i64>, cpu_s: u32) {
    for id in ids {
        hub.script_audit_work(AuditReply {
            assigned: Some(Assignment {
                id,
                commit: tip.clone(),
                lane: Lane::Ui,
                family: "seeds".to_owned(),
                omitted: None,
                ticket: Some(TicketId::new("T.1").unwrap()),
                max_cpu_s: Some(cpu_s),
                expires: Some(at.plus_seconds(4.0 * 3600.0)),
                matrix: None,
            }),
            ..AuditReply::default()
        });
        hub.script_audit_work(AuditReply::default());
    }
}

fn nightly(f: &Fixture, trees: &TreeFixture) -> (AuditVerb, TreeLease, Commit) {
    let lease = trees.lease("T.1", false);
    let pin = refs::first_parents(&lease.path, &trees.tip(), 2).unwrap()[1].clone();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));
    let mut idle = f.idle();
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);
    idle.settings.shared_cores = 2;

    (
        AuditVerb {
            idle: Arc::new(idle),
        },
        lease,
        pin,
    )
}

fn assert_restored(lease: &TreeLease) {
    assert_eq!(refs::head(&lease.path).unwrap(), lease.at);
    assert_eq!(
        refs::branch(&lease.path).unwrap().as_ref(),
        Some(&lease.branch)
    );
    assert!(
        ignite_git::save::uncommitted(&lease.path)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_nightly_audit_reports_slice_progress_and_continues_after_the_wall_limit() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 2);
    let (mut verb, lease, pin) = nightly(&f, &trees);
    // One command plays each batch, and too little of the allowance is left to ask for more.
    Arc::get_mut(&mut verb.idle).unwrap().settings.shared_cores = 1;
    let history = || git(&lease.path, &["reflog", "--format=%H", "HEAD"]);
    let before = history();
    let launcher = Arc::new(AdvancingSlices {
        clock: f.clock.clone(),
        outputs: verb.idle.settings.outputs.clone(),
        slice_s: 40.0 * 60.0,
        pin: pin.clone(),
        next_batch: AtomicUsize::new(0),
        in_activity: AtomicBool::new(true),
    });
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = launcher.clone();

    let start = f.clock.now();
    script_jobs(&f.hub, &pin, start, 10..=12, 2700);

    let steps = Steps::new(f.clock.clone());
    let activity = steps.begin(Kind::Verb("audit".to_owned()), Work::default());
    let observed = activity.subscribe();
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
            && reply.text.contains(
                "0 assignments started with saved checks and took 0 seconds of wall time"
            )
            && reply.text.contains("ignite audit --nightly T.1"),
        "{}",
        reply.text
    );
    assert!(launcher.in_activity.load(Ordering::SeqCst));

    // Each batch claims and pays for its own work, but both share one checkout.
    assert_eq!(launcher.next_batch.load(Ordering::SeqCst), 2);
    let requests = f.hub.audit_work_requests();
    let [
        AuditRequest::Nightly { .. },
        AuditRequest::Finish(first),
        AuditRequest::Nightly { .. },
        AuditRequest::Finish(second),
    ] = requests.as_slice()
    else {
        panic!("unexpected nightly requests: {requests:?}");
    };
    assert_eq!((first.id, second.id), (10, 11));
    assert_eq!((first.cpu_s, second.cpu_s), (8., 8.));
    // Unfinished keeps the detached pin so the continuation does not bounce through
    // the ticket branch and force Cargo to rebuild unchanged sources.
    assert_eq!(refs::head(&lease.path).unwrap(), pin);
    assert_eq!(refs::branch(&lease.path).unwrap(), None);
    assert_eq!(history(), format!("{pin}\n{before}"));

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
    assert_restored(&lease);
    assert_eq!(history(), format!("{}\n{pin}\n{before}", lease.at));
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

struct TimeoutFirstWave {
    clock: Arc<FakeClock>,
    seeds: Arc<dyn Launcher>,
    timed_out: Mutex<Vec<Vec<String>>>,
}

impl Launcher for TimeoutFirstWave {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args[1] != "run" {
            return self.seeds.run(spec);
        }
        let mut timed_out = self.timed_out.lock().unwrap();
        if timed_out.len() < 4 {
            timed_out.push(spec.args[2..].to_vec());
            return RunResult {
                exit: None,
                output: PathBuf::from("hung.log"),
                usage: Usage {
                    cpu_s: 20.,
                    ..Usage::default()
                },
                hung: true,
            };
        }
        drop(timed_out);
        self.clock.advance((spec.args.len() - 2) as f64);
        let mut result = self.seeds.run(spec);
        result.usage.cpu_s = (spec.args.len() - 2) as f64;
        result
    }
}

#[test]
fn nightly_keeps_every_undispatched_check_when_all_four_commands_time_out() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let mut idle = f.idle();
    idle.nightly_checkout(Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    )));
    idle.rerun = Arc::new(NothingToBuild);

    // Four workers each take four checks. The next batch can finish all 49 left over.
    let checks: Vec<_> = (0..65).map(|i| format!("seeds:s{i:02}")).collect();
    *f.seeds.next.lock().unwrap() = checks
        .iter()
        .map(|name| format!(r#"{{"check":"{name}"}}"#))
        .collect();
    let launcher = Arc::new(TimeoutFirstWave {
        clock: f.clock.clone(),
        seeds: f.seeds.clone(),
        timed_out: Mutex::default(),
    });
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = launcher.clone();
    script_jobs(&f.hub, &trees.tip(), f.clock.now(), 10..=11, 1800);
    let verb = crate::idle::AuditVerb {
        idle: Arc::new(idle),
    };
    let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);

    let timed_out = launcher.timed_out.lock().unwrap();
    assert!(
        timed_out.iter().any(|slice| reply.text.contains(&format!(
            "time limit (first listed of 4 checks: {})",
            slice[0]
        ))) && reply
            .text
            .contains("1 assignment started with saved checks and took 49 seconds of wall time"),
        "{}",
        reply.text
    );
    let mut attempted = timed_out.concat();
    attempted.sort();
    assert_eq!(attempted, checks[..16]);
    let runs = f.seed_runs();
    assert_eq!(runs.iter().filter(|args| args[1] == "next").count(), 1);
    let mut passed: Vec<_> = runs
        .iter()
        .filter(|args| args[1] == "run")
        .flat_map(|args| args[2..].iter().cloned())
        .collect();
    passed.sort();
    assert_eq!(passed, checks[16..]);

    let requests = f.hub.audit_work_requests();
    let [
        AuditRequest::Nightly { .. },
        AuditRequest::Finish(first),
        AuditRequest::Nightly { .. },
        AuditRequest::Finish(second),
        AuditRequest::Nightly { .. },
    ] = requests.as_slice()
    else {
        panic!("unexpected nightly requests: {requests:?}");
    };
    assert_eq!(first.outcome, None);
    assert!(!first.stopped);
    assert!((first.cpu_s - 80.).abs() < 1e-8);
    assert_eq!(second.outcome, Some(Outcome::Pass));
    assert!((second.cpu_s - 49.).abs() < 1e-8);
}

/// Interrupt a batch after it produces a result, before the hub receives it.
struct Interrupt {
    seeds: Arc<dyn Launcher>,
    outage: Option<Arc<FakeHub>>,
}

impl Launcher for Interrupt {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let mut run = self.seeds.run(spec);
        if spec.args.get(1).map(String::as_str) == Some("run") {
            run.usage.cpu_s = 1.;
            if let Some(hub) = &self.outage {
                hub.set_unreachable(true);
            } else {
                crate::steps::current().unwrap().request_stop().unwrap();
            }
        }
        run
    }
}

#[test]
fn a_stop_or_an_unreachable_hub_returns_the_branch_before_another_claim() {
    for outage in [false, true] {
        let f = Fixture::new();
        let trees = TreeFixture::with_landing(1, 0, 2);
        let (verb, lease, pin) = nightly(&f, &trees);
        script_jobs(&f.hub, &pin, f.clock.now(), 1..=2, 1800);
        f.seeds
            .next
            .lock()
            .unwrap()
            .push(r#"{"check": "seeds:s1", "inputs": ["src/**"]}"#.to_owned());
        let mut ctx = f.ctx.clone();
        ctx.tree = Some(lease.tree.clone());
        ctx.launcher = Arc::new(Interrupt {
            seeds: f.seeds.clone(),
            outage: outage.then(|| f.hub.clone()),
        });
        let steps = Steps::new(f.clock.clone());
        let activity = steps.begin(Kind::Verb("audit".to_owned()), Work::default());
        let _entered = activity.enter();
        let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));
        assert_restored(&lease);
        if outage {
            assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
        } else {
            assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
            assert!(matches!(f.hub.audit_work_requests().as_slice(),
                [AuditRequest::Nightly { .. }, AuditRequest::Finish(done)] if done.outcome == Some(Outcome::Pass)));
        }
    }
}

/// On 2026-12-15 and 2026-12-16 the nightly `exhaust` audit listed 8 checks that its `run`
/// command skipped while exiting 0. They stayed in the saved batch after every batch with a
/// result, ran alone next without one, and used about 2000 CPU seconds a night.
#[test]
fn a_check_a_finished_run_skips_is_a_failure_and_is_not_played_again() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 2);
    let (verb, lease, pin) = nightly(&f, &trees);
    script_jobs(&f.hub, &pin, f.clock.now(), 1..=2, 1800);
    *f.seeds.next.lock().unwrap() = vec![
        r#"{"check": "seeds:s1", "inputs": ["src/**"]}"#.to_owned(),
        r#"{"check": "seeds:s2", "inputs": ["src/**"]}"#.to_owned(),
    ];
    f.seeds.silent.lock().unwrap().push("seeds:s2".to_owned());
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let requests = f.hub.audit_work_requests();
    let finishes: Vec<_> = requests
        .iter()
        .filter_map(|r| match r {
            AuditRequest::Finish(done) => Some(done),
            _ => None,
        })
        .collect();
    let [first, second] = finishes.as_slice() else {
        panic!("unexpected nightly requests: {requests:?}");
    };
    assert_eq!(first.outcome, Some(Outcome::Fail));
    assert_eq!(first.finds.len(), 1);
    assert_eq!(first.finds[0].check.as_str(), "seeds:s2");
    assert!(
        first.finds[0].output.contains("without reporting"),
        "{}",
        first.finds[0].output
    );
    // The second batch asks `next` again, which lists both checks, and runs neither.
    assert_eq!(second.outcome, None);
    let runs = f.seed_runs();
    let mut played: Vec<_> = runs
        .iter()
        .filter(|args| args[1] == "run")
        .flat_map(|args| args[2..].iter().cloned())
        .collect();
    played.sort();
    assert_eq!(played, ["seeds:s1", "seeds:s2"], "{runs:?}");
    assert_restored(&lease);
}

/// Passes every command to the fake checks and keeps what it was asked to run.
struct Recorded {
    seeds: Arc<dyn Launcher>,
    specs: Mutex<Vec<CommandSpec>>,
}

impl Launcher for Recorded {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.specs.lock().unwrap().push(spec.clone());
        self.seeds.run(spec)
    }
}

/// On 2026-12-17 every nightly `exhaust` command spent its 450-second share of the batch
/// compiling the cards test binary, which the build manager had counted as current, so no check
/// reported. The product's own build command now runs first, without that share.
///
/// On 2026-12-18 that build ran in the product's `engine` directory and looked for the pack's
/// `CARGO_HOME` beside it, found none, and built under another `CARGO_HOME` than the checks
/// use, so each check compiled every registry crate again and none reported. The build runs in
/// its product's directory with the same `CARGO_HOME` as the checks.
#[test]
fn a_nightly_batch_builds_its_products_before_its_checks_without_the_command_share() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 2);
    let (verb, lease, pin) = nightly(&f, &trees);
    let text = super::super::EXPLORE.replace(
        "inputs = [\"src/**\"]",
        "inputs = [\"src/**\"]\nneeds = [\"seed-build\"]\n\n[product.seed-build]\nbuild = \"seeds build\"\ndir = \"engine\"\ninputs = [\"src/**\"]\noutputs = [\"target\"]",
    );
    let manifest =
        ignite_core::manifest::Manifest::from_files(&[(PathBuf::from("checks/seeds.toml"), text)])
            .unwrap();
    let mut idle = Arc::into_inner(verb.idle).unwrap();
    idle.settings.manifest = manifest.into();
    let verb = AuditVerb {
        idle: Arc::new(idle),
    };
    let home = f.dir.join("pack-cargo-home");
    std::fs::create_dir_all(&home).unwrap();
    crate::trees::record_pack_cargo_home(&lease.path, &home);
    script_jobs(&f.hub, &pin, f.clock.now(), 1..=1, 1800);
    *f.seeds.next.lock().unwrap() =
        vec![r#"{"check": "seeds:s1", "inputs": ["src/**"]}"#.to_owned()];
    let launcher = Arc::new(Recorded {
        seeds: f.seeds.clone(),
        specs: Mutex::default(),
    });
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = launcher.clone();
    let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);

    let specs = launcher.specs.lock().unwrap();
    let verbs: Vec<_> = specs.iter().map(|s| s.args[1].as_str()).collect();
    assert_eq!(verbs, ["build", "next", "run"], "{specs:?}");
    let (build, run) = (&specs[0], &specs[2]);
    assert!(build.hang_limit_s.is_none_or(|s| s > 1800), "{build:?}");
    assert!(run.hang_limit_s.is_some_and(|s| s <= 1800), "{run:?}");
    assert_eq!(build.cwd, run.cwd.join("engine"));
    let cargo_home = |spec: &CommandSpec| {
        spec.env
            .iter()
            .find(|(k, _)| k == "CARGO_HOME")
            .map(|(_, v)| v.clone())
    };
    let home = Some(home.display().to_string());
    assert_eq!(cargo_home(build), home, "{build:?}");
    assert_eq!(cargo_home(run), home, "{run:?}");
    assert_restored(&lease);
}

/// Passes every command to the fake checks, except that the checks in `fixed` pass when they
/// run at `fix`, as a fault that a later landing removed.
struct FixedAt {
    seeds: Arc<dyn Launcher>,
    fix: Commit,
    fixed: Vec<String>,
}

impl Launcher for FixedAt {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let at_fix = refs::head(&spec.cwd).unwrap() == self.fix;
        if spec.args.get(1).map(String::as_str) != Some("run") || !at_fix {
            return self.seeds.run(spec);
        }
        let mut rest = spec.clone();
        rest.args.retain(|arg| !self.fixed.contains(arg));
        let result = self.seeds.run(&rest);
        let (_, file) = spec
            .env
            .iter()
            .find(|(k, _)| k == "IGNITE_RESULTS")
            .unwrap();
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let passes = self
            .fixed
            .iter()
            .map(|name| format!(r#"{{"check": "{name}", "outcome": "pass"}}"#));
        let text = std::iter::once(text)
            .chain(passes)
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(file, text).unwrap();
        result
    }
}

/// On 2026-12-18 a cloud batch's soft lock reached the hub 77 commits behind `master`, and its
/// worker closed the ticket with nothing to land when the seed passed at the newest commit. The
/// batch now plays its failures again at the remote `master` before it reports them.
#[test]
fn a_nightly_batch_plays_its_failures_again_at_the_newer_master() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 2);
    let (verb, lease, pin) = nightly(&f, &trees);
    let green = trees.tip();
    assert_ne!(pin, green);
    script_jobs(&f.hub, &pin, f.clock.now(), 1..=1, 1800);
    *f.seeds.next.lock().unwrap() = ["s1", "s2", "s3"]
        .map(|s| format!(r#"{{"check": "seeds:{s}", "inputs": ["src/**"]}}"#))
        .to_vec();
    for failing in ["seeds:s2", "seeds:s3"] {
        f.seeds
            .outcomes
            .lock()
            .unwrap()
            .insert(failing.to_owned(), Outcome::Fail);
    }
    let git = ignite_core::fakes::FakeGit::default();
    git.set_tip("master", green.clone());
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.git = Arc::new(git);
    ctx.launcher = Arc::new(FixedAt {
        seeds: f.seeds.clone(),
        fix: green.clone(),
        fixed: vec!["seeds:s2".to_owned()],
    });
    let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);

    let requests = f.hub.audit_work_requests();
    let Some(AuditRequest::Finish(done)) = requests
        .iter()
        .find(|r| matches!(r, AuditRequest::Finish(_)))
    else {
        panic!("unexpected nightly requests: {requests:?}");
    };
    let mut rechecks: Vec<_> = done
        .finds
        .iter()
        .map(|find| {
            (
                find.check.as_str(),
                find.commit.clone(),
                find.recheck.clone(),
            )
        })
        .collect();
    rechecks.sort_by_key(|(check, ..)| *check);
    let at = |outcome| {
        Some(Recheck {
            commit: green.clone(),
            outcome,
        })
    };
    assert_eq!(
        rechecks,
        [
            ("seeds:s2", pin.clone(), at(Outcome::Pass)),
            ("seeds:s3", pin.clone(), at(Outcome::Fail)),
        ]
    );
    let replays: Vec<_> = f
        .seed_runs()
        .into_iter()
        .filter(|args| args[1] == "run")
        .map(|args| args[2..].to_vec())
        .collect();
    // The two replays run at once. `FixedAt` answers for the fixed check itself.
    assert_eq!(replays[3..].concat(), ["seeds:s3"], "{replays:?}");
    assert_restored(&lease);
}

struct PassingThenMissing {
    clock: Arc<FakeClock>,
    seeds: Arc<super::super::Seeds>,
    advance_s: f64,
    batch: AtomicUsize,
}

impl Launcher for PassingThenMissing {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) == Some("next") {
            let n = self.batch.fetch_add(1, Ordering::SeqCst);
            *self.seeds.next.lock().unwrap() = if n == 0 {
                (0..8)
                    .map(|i| format!(r#"{{"check": "seeds:p{i}", "inputs": ["src/**"]}}"#))
                    .collect()
            } else {
                let suffix = if n == 3 {
                    "é".repeat(150)
                } else {
                    String::new()
                };
                vec![format!(
                    r#"{{"check": "seeds:miss_{n}{suffix}", "inputs": ["src/**"]}}"#
                )]
            };
            return self.seeds.run(spec);
        }
        if spec.args.get(1).map(String::as_str) != Some("run") {
            return self.seeds.run(spec);
        }
        self.clock.advance(self.advance_s);
        let checks = &spec.args[2..];
        if checks.iter().any(|c| c.starts_with("seeds:miss_")) {
            return RunResult {
                exit: None,
                output: PathBuf::from("hung.log"),
                usage: Usage {
                    cpu_s: 20.,
                    ..Usage::default()
                },
                hung: true,
            };
        }
        let mut result = self.seeds.run(spec);
        result.usage.cpu_s = checks.len() as f64;
        result
    }
}

#[test]
fn nightly_continuation_after_recovered_miss_distinguishes_charged_and_result_cpu() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 2);
    let (mut verb, lease, pin) = nightly(&f, &trees);
    let mut idle = Arc::into_inner(verb.idle).unwrap();
    idle.settings.shared_cores = 1;
    verb = AuditVerb {
        idle: Arc::new(idle),
    };
    script_jobs(&f.hub, &pin, f.clock.now(), 10..=12, 1800);

    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = Arc::new(PassingThenMissing {
        clock: f.clock.clone(),
        seeds: f.seeds.clone(),
        advance_s: 40.0 * 60.0,
        batch: AtomicUsize::new(0),
    });

    let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .starts_with("Unfinished: 1 batches with a result (0 with failures) used 8 CPU seconds; 1 run without a result used 20 CPU seconds (time limit before a result from seeds:miss_1), 28 CPU seconds charged total.")
            && reply.text.contains("0 assignments started with saved checks and took 0 seconds of wall time")
            && reply.text.contains("ignite audit --nightly T.1"),
        "{}",
        reply.text
    );
    let finished: Vec<_> = f
        .hub
        .audit_work_requests()
        .into_iter()
        .filter_map(|req| match req {
            AuditRequest::Finish(done) => Some(done),
            _ => None,
        })
        .collect();
    assert_eq!(finished.len(), 2);
    assert_eq!(finished[0].outcome, Some(Outcome::Pass));
    assert!((finished[0].cpu_s - 8.0).abs() < 1e-8);
    assert_eq!(finished[1].outcome, None);
    assert!((finished[1].cpu_s - 20.0).abs() < 1e-8);
}

#[test]
fn nightly_no_result_exit_includes_terminal_and_recovered_misses_in_tally() {
    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 2);
    let (mut verb, lease, pin) = nightly(&f, &trees);
    let mut idle = Arc::into_inner(verb.idle).unwrap();
    idle.settings.shared_cores = 1;
    verb = AuditVerb {
        idle: Arc::new(idle),
    };
    script_jobs(&f.hub, &pin, f.clock.now(), 10..=13, 1800);

    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = Arc::new(PassingThenMissing {
        clock: f.clock.clone(),
        seeds: f.seeds.clone(),
        advance_s: 10.0 * 60.0,
        batch: AtomicUsize::new(0),
    });

    let reply = verb.run(&ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.starts_with("No result:")
            && reply
                .text
                .contains("1 batches with a result (0 with failures) used 8 CPU seconds; 3 runs without a result used 60 CPU seconds (time limit before a result from seeds:miss_1")
            && reply.text.contains("68 CPU seconds charged total")
            && reply.text.contains("0 assignments started with saved checks and took 0 seconds of wall time"),
        "{}",
        reply.text
    );
    let (_, details) = reply.text.split_once("seconds: ").unwrap();
    let (reason, summary) = details.split_once(". 1 batches").unwrap();
    assert!(reason.starts_with("time limit before a result from seeds:miss_3"));
    assert!(reason.ends_with("..."));
    assert_eq!(reason.chars().count(), 120);
    assert!(summary.contains(reason));
    let finished: Vec<_> = f
        .hub
        .audit_work_requests()
        .into_iter()
        .filter_map(|req| match req {
            AuditRequest::Finish(done) => Some(done),
            _ => None,
        })
        .collect();
    assert_eq!(finished.len(), 4);
    assert_eq!(finished[0].outcome, Some(Outcome::Pass));
    assert!((finished[0].cpu_s - 8.0).abs() < 1e-8);
    for done in &finished[1..] {
        assert_eq!(done.outcome, None);
        assert!((done.cpu_s - 20.0).abs() < 1e-8);
    }
}
#[path = "preempt_nightly_retry_tests.rs"]
mod retry;
