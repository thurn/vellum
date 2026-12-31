//! A funded scheduled audit takes the last free landing tree, and a landing that then needs it
//! stops the audit and takes the tree.

use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use ignite_core::ids::{CheckName, Commit, Handle, TreeId};
use ignite_core::protocol::Usage;
use ignite_core::traits::{CommandSpec, Launcher, Result, RunResult};

use super::Fixture;
use super::launch::{Processes, Runner};
use crate::idle::IdleHost;
use crate::steps::{Kind, Work};
use crate::trees::{Trees, tests::Fixture as TreeFixture};

/// The daemon's side of a verb process's leases for the idle job `owner` (see
/// `crate::host::landing`): the machine's landing trees, recorded as the job's.
struct JobTrees {
    trees: Trees,
    owner: Handle,
}

impl IdleHost for JobTrees {
    fn lease(&self, commit: &Commit) -> Result<Option<(TreeId, std::path::PathBuf)>> {
        let lease = self.trees.lease_landing_keeping(
            crate::idle::LANDING_HOLDER,
            Some(&self.owner),
            commit,
            1,
        )?;
        Ok(lease.map(|lease| (lease.tree, lease.path)))
    }

    fn lease_preemptible(&self, commit: &Commit) -> Result<Option<(TreeId, std::path::PathBuf)>> {
        let lease = self.trees.lease_landing_keeping(
            crate::idle::AUDIT_HOLDER,
            Some(&self.owner),
            commit,
            0,
        )?;
        Ok(lease.map(|lease| (lease.tree, lease.path)))
    }

    fn release(&self, tree: &TreeId, built_at: Option<&Commit>) -> Result<()> {
        self.trees.release_landing(tree, built_at)
    }

    fn commits_between(&self, _: &Commit, _: &Commit) -> Result<usize> {
        Ok(0)
    }
}

/// Audit builds that need nothing.
struct NothingToBuild;

impl crate::idle::Rerun for NothingToBuild {
    fn rerun(&self, _: &crate::server::Context, _: &TreeId, _: &CheckName) -> crate::idle::Reran {
        unreachable!("a differential audit reruns no check")
    }

    fn prepare_audit(
        &self,
        _: &crate::server::Context,
        _: &TreeId,
        _: &str,
        _: &[String],
    ) -> Result<()> {
        Ok(())
    }
}

/// The family's commands: `next` as the seeds fake answers it, and `run`, which says it started
/// and then runs until its job is asked to stop, when its supervisor ends it.
struct UntilStopped {
    seeds: Arc<dyn Launcher>,
    job: Arc<crate::steps::Activity>,
    running: Mutex<mpsc::Sender<()>>,
}

impl Launcher for UntilStopped {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) != Some("run") {
            return self.seeds.run(spec);
        }
        self.running.lock().unwrap().send(()).unwrap();
        assert!(self.job.wait_stop_requested(Duration::from_secs(60)));
        RunResult {
            exit: None,
            output: std::path::PathBuf::from("ended.log"),
            usage: Usage {
                cpu_s: 3.0,
                ..Usage::default()
            },
            hung: false,
        }
    }
}

/// A machine with two landing trees whose tip round keeps one. A funded scheduled audit leases
/// the other, the last free one, and runs. A landing that then asks for a tree stops the audit
/// and gets its tree, and `ignite audit --status` counts the audit's run as stopped. Before, the
/// audit asked to leave a tree free, found none, and never ran.
#[test]
fn a_landing_stops_a_scheduled_audit_on_the_last_free_tree_and_takes_it() {
    use ignite_core::explore::{AuditRequest, Audits};
    use ignite_store::hub::audits as hub_audits;

    let f = Fixture::new();
    let trees = TreeFixture::with_landing(0, 2, 1);
    let tip = trees.tip();
    let kept = trees
        .trees
        .lease_landing("tip round", &tip)
        .unwrap()
        .unwrap();
    f.seeds.next.lock().unwrap().extend(super::next_lines(&[
        r#"{"check": "seeds:s1", "inputs": ["src/**"]}"#,
    ]));

    // The hub assigns the audit when a differential family has accrued debt.
    let mut hub = ignite_store::hub::open_in_memory().unwrap();
    let policy = Audits {
        persistent_percent: 2.0,
        differential_families: vec!["seeds".to_owned()],
        ..Audits::default()
    };
    hub_audits::publish(&hub, &policy).unwrap();
    let now = ignite_core::traits::Clock::now(f.clock.as_ref());
    hub.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES(?1,?1,?2)",
        [tip.as_str(), now.plus_seconds(-7200.).to_string().as_str()],
    )
    .unwrap();
    let poll = AuditRequest::Poll {
        master: tip.clone(),
        os: ignite_core::config::Os::Macos,
        cores: 8,
        available: vec!["seeds".to_owned()],
    };
    hub_audits::work(&mut hub, "m-1", &poll, now.plus_seconds(-3600.)).unwrap();
    let assigned = hub_audits::work(&mut hub, "m-1", &poll, now).unwrap();
    assert!(assigned.assigned.as_ref().unwrap().ticket.is_none());
    f.hub.script_audit_work(assigned);

    let owner = Handle::new("I-1").unwrap();
    trees.record_handle(owner.as_str(), "running");
    let job_activity =
        crate::steps::global().begin(Kind::Verb("idle-job".to_owned()), Work::default());
    job_activity.attach_handle(&owner);
    let (running, started) = mpsc::channel();
    let mut ctx = f.ctx.clone();
    ctx.config.audits.persistent_percent = 2.0;
    ctx.git = Arc::new({
        let git = ignite_core::fakes::FakeGit::default();
        git.set_tip("master", tip.clone());
        git
    });
    ctx.launcher = Arc::new(UntilStopped {
        seeds: f.seeds.clone(),
        job: job_activity.clone(),
        running: Mutex::new(running),
    });
    let processes = Arc::new(Processes::default());
    assert!(
        f.idle()
            .drive_scheduled(&ctx, &Runner(processes.clone()), 8)
            .unwrap()
    );
    let job = processes.started.lock().unwrap()[0].1.clone();
    let mut idle = f.idle();
    idle.host = Arc::new(JobTrees {
        trees: trees.trees.clone(),
        owner: owner.clone(),
    });
    idle.rerun = Arc::new(NothingToBuild);

    let (landing, ran) = thread::scope(|scope| {
        let audit = scope.spawn(|| {
            let _entered = job_activity.enter();
            let ran = idle.run(&ctx, &job);
            job_activity.finish();
            ran
        });
        if started.recv_timeout(Duration::from_secs(60)).is_err() {
            let ran = audit.join().unwrap();
            panic!("the audit never ran in the last free tree: {ran:?}");
        }
        let landing = trees.trees.lease_landing("land", &tip).unwrap();
        (landing, audit.join().unwrap())
    });

    let landing = landing.expect("the landing takes the audit's tree");
    assert_ne!(landing.tree, kept.tree);
    assert!(job_activity.stop_requested());
    assert!(ran.is_ok(), "{ran:?}");
    let finished: Vec<_> = f
        .hub
        .audit_work_requests()
        .into_iter()
        .filter(|request| matches!(request, AuditRequest::Finish(_)))
        .collect();
    let [AuditRequest::Finish(done)] = finished.as_slice() else {
        panic!("{finished:?}");
    };
    assert!(done.stopped && done.outcome.is_none(), "{done:?}");
    hub_audits::work(&mut hub, "m-1", &finished[0], now).unwrap();
    let status = hub_audits::work(&mut hub, "m-1", &AuditRequest::Status, now)
        .unwrap()
        .status_text();
    assert!(status.contains("1 stopped without a result"), "{status}");
    assert!(status.contains("0 never started"), "{status}");
}

/// The family's `run` command, stopped at its time limit after it wrote both of its checks'
/// results: the last one written may be unfinished, so only the first counts.
struct CutShort {
    seeds: Arc<dyn Launcher>,
}

impl Launcher for CutShort {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) != Some("run") {
            return self.seeds.run(spec);
        }
        let (_, file) = spec
            .env
            .iter()
            .find(|(k, _)| k == "IGNITE_RESULTS")
            .unwrap();
        let lines: Vec<_> = spec.args[2..]
            .iter()
            .map(|name| format!(r#"{{"check": "{name}", "outcome": "pass"}}"#))
            .collect();
        std::fs::write(file, lines.join("\n")).unwrap();
        RunResult {
            exit: None,
            output: std::path::PathBuf::from("hung.log"),
            usage: Usage {
                cpu_s: 450.0,
                ..Usage::default()
            },
            hung: true,
        }
    }
}

/// A batch command stopped at its time limit keeps the results of the checks it finished, and
/// the check it was inside stays in the saved batch. Before, the whole batch had no result: on
/// 2026-12-13 the nightly `exhaust` and `fuzz` audits spent 3878 CPU seconds that way.
#[test]
fn a_batch_cut_short_keeps_the_checks_it_finished_and_plays_the_rest_later() {
    use ignite_core::explore::{Assignment, AuditRequest, Lane};
    use ignite_core::protocol::Outcome;

    let f = Fixture::new();
    let trees = TreeFixture::with_landing(0, 2, 1);
    let tip = trees.tip();
    f.seeds.next.lock().unwrap().extend(super::next_lines(&[
        r#"{"check": "seeds:s1", "inputs": ["src/**"]}"#,
        r#"{"check": "seeds:s2", "inputs": ["src/**"]}"#,
    ]));
    let owner = Handle::new("I-1").unwrap();
    trees.record_handle(owner.as_str(), "running");
    let mut ctx = f.ctx.clone();
    ctx.launcher = Arc::new(CutShort {
        seeds: f.seeds.clone(),
    });
    let mut idle = f.idle();
    idle.host = Arc::new(JobTrees {
        trees: trees.trees.clone(),
        owner,
    });
    idle.rerun = Arc::new(NothingToBuild);
    let job = Assignment {
        id: 7,
        commit: tip.clone(),
        lane: Lane::Differential,
        family: "seeds".to_owned(),
        omitted: None,
        ticket: None,
        max_cpu_s: None,
        expires: None,
        matrix: None,
    };

    let ran = idle.run_assignment(&ctx, &job, None).unwrap();

    assert_eq!(ran.outcome, Some(Outcome::Pass), "{:?}", ran.why);
    let left = idle.state().batches[&format!("audit:{tip}:seeds")].clone();
    let names: Vec<_> = left.iter().map(|c| c.check.to_string()).collect();
    assert_eq!(names, ["seeds:s2"]);
    let finished: Vec<_> = f
        .hub
        .audit_work_requests()
        .into_iter()
        .filter_map(|request| match request {
            AuditRequest::Finish(done) => Some(done),
            _ => None,
        })
        .collect();
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].outcome, Some(Outcome::Pass));
}

/// Builds two products through `ctx.builds.ensure_for`, failing if either build fails, as
/// `Checks::audit_builds` does.
struct TwoProducts;

impl crate::idle::Rerun for TwoProducts {
    fn rerun(&self, _: &crate::server::Context, _: &TreeId, _: &CheckName) -> crate::idle::Reran {
        unreachable!("a differential audit reruns no check")
    }

    fn prepare_audit(
        &self,
        ctx: &crate::server::Context,
        tree: &TreeId,
        family: &str,
        _: &[String],
    ) -> Result<()> {
        let who = ignite_core::traits::BuildFor {
            class: ignite_core::protocol::Class::Idle,
            ticket: None,
            session: None,
            retry_failure: true,
            reserve: Some(ignite_core::traits::Reserve::Audit),
            sweep_cores: None,
            family: Some(family.to_owned()),
        };
        for product in ["heavy", "env"] {
            if matches!(
                ctx.builds.ensure_for(tree, product, &[], &who),
                ignite_core::traits::BuildResult::Failed { .. }
            ) {
                return Err(ignite_core::traits::Error::Io(format!(
                    "audit build {product} failed"
                )));
            }
        }
        Ok(())
    }
}

/// A fake build manager whose first product uses more CPU seconds than one nightly batch's
/// 1800-second cap, followed by a tiny second product.
struct HeavyColdBuild;

impl ignite_core::traits::Builds for HeavyColdBuild {
    fn ensure(&self, _: &TreeId, _: &str, _: &[String]) -> ignite_core::traits::BuildResult {
        unreachable!("audit builds use ensure_for")
    }

    fn selected(&self, _: &TreeId, _: &str, _: &[String]) -> Vec<String> {
        Vec::new()
    }

    fn ensure_for(
        &self,
        _: &TreeId,
        product: &str,
        _: &[String],
        _: &ignite_core::traits::BuildFor,
    ) -> ignite_core::traits::BuildResult {
        let cpu_s = if product == "heavy" { 2450.0 } else { 2.0 };
        ignite_core::traits::BuildResult::Built {
            units: Vec::new(),
            usage: Usage {
                cpu_s,
                ..Usage::default()
            },
        }
    }
}

/// A cold product build that exceeds one nightly batch's 1800 CPU-second cap still builds the
/// remaining products, runs the batch's checks, records an outcome, and reports the combined
/// build and command CPU time. Before, the second product failed with an empty log and the
/// batch ended without a result.
#[test]
fn a_cold_build_past_the_batch_cap_still_builds_and_runs_checks() {
    use ignite_core::explore::{Assignment, AuditRequest, Lane};
    use ignite_core::protocol::Outcome;

    let f = Fixture::new();
    let trees = TreeFixture::with_landing(0, 2, 1);
    let tip = trees.tip();
    f.seeds.next.lock().unwrap().extend(super::next_lines(&[
        r#"{"check": "seeds:s1", "inputs": ["src/**"]}"#,
    ]));
    let owner = Handle::new("I-1").unwrap();
    trees.record_handle(owner.as_str(), "running");
    let mut ctx = f.ctx.clone();
    ctx.builds = Arc::new(HeavyColdBuild);
    let mut idle = f.idle();
    idle.host = Arc::new(JobTrees {
        trees: trees.trees.clone(),
        owner,
    });
    idle.rerun = Arc::new(TwoProducts);
    let job = Assignment {
        id: 8,
        commit: tip,
        lane: Lane::Differential,
        family: "seeds".to_owned(),
        omitted: None,
        ticket: None,
        max_cpu_s: Some(1800),
        expires: Some(ctx.clock.now().plus_seconds(3600.0)),
        matrix: None,
    };

    let ran = idle.run_assignment(&ctx, &job, None).unwrap();

    assert_eq!(ran.outcome, Some(Outcome::Pass), "{:?}", ran.why);
    assert!(
        ran.cpu_s >= 2452.0,
        "expected build + run CPU, got {}",
        ran.cpu_s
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
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].outcome, Some(Outcome::Pass));
    assert!(
        finished[0].cpu_s >= 2452.0,
        "expected reported build + run CPU, got {}",
        finished[0].cpu_s
    );
}

/// Runs nightly slices across four workers: the first slice waits until all four workers have
/// started and until the other workers have drained the remaining slices, proving both that a
/// 4-core container runs four parallel workers (not `max_per_command()` = 2) and that a slow
/// slice does not stall the other three cores behind a static chunk barrier.
struct FourWayQueue {
    seeds: Arc<dyn Launcher>,
    started: Arc<std::sync::Barrier>,
    remaining: Arc<std::sync::atomic::AtomicUsize>,
    drained: (Mutex<bool>, std::sync::Condvar),
}

impl Launcher for FourWayQueue {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) != Some("run") {
            return self.seeds.run(spec);
        }
        let checks = &spec.args[2..];
        if checks.iter().any(|c| c == "seeds:s0") {
            // Wait until all 4 workers are active concurrently.
            self.started.wait();
            // Then wait until the other 3 workers have finished every other check in the batch.
            let (lock, cv) = &self.drained;
            let mut done = lock.lock().unwrap();
            while !*done {
                let (guard, timeout) = cv.wait_timeout(done, Duration::from_secs(10)).unwrap();
                done = guard;
                assert!(
                    !timeout.timed_out(),
                    "other workers did not drain the queue"
                );
            }
        } else if checks
            .iter()
            .any(|c| matches!(c.as_str(), "seeds:s1" | "seeds:s2" | "seeds:s3"))
        {
            self.started.wait();
        }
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
        if !checks.iter().any(|c| c == "seeds:s0")
            && self
                .remaining
                .fetch_sub(checks.len(), std::sync::atomic::Ordering::SeqCst)
                == checks.len()
        {
            let (lock, cv) = &self.drained;
            *lock.lock().unwrap() = true;
            cv.notify_all();
        }
        RunResult {
            exit: Some(0),
            output: std::path::PathBuf::from("ok.log"),
            usage: Usage {
                cpu_s: checks.len() as f64,
                ..Usage::default()
            },
            hung: false,
        }
    }
}

#[test]
fn a_fleet_nightly_batch_uses_all_four_shared_cores_and_steals_slices_around_a_slow_check() {
    use crate::server::Verb;
    use ignite_core::explore::{Assignment, Lane};
    use ignite_core::explore::{AuditReply, AuditRequest};
    use ignite_core::ids::TicketId;
    use ignite_core::protocol::Outcome;

    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let tip = trees.tip();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));
    let lines: Vec<String> = (0..12)
        .map(|i| format!(r#"{{"check": "seeds:s{i}", "inputs": ["src/**"]}}"#))
        .collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    f.seeds
        .next
        .lock()
        .unwrap()
        .extend(super::next_lines(&refs));

    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = Arc::new(FourWayQueue {
        seeds: f.seeds.clone(),
        started: Arc::new(std::sync::Barrier::new(4)),
        remaining: Arc::new(std::sync::atomic::AtomicUsize::new(11)),
        drained: (Mutex::new(false), std::sync::Condvar::new()),
    });
    let mut idle = f.idle();
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);
    let job = Assignment {
        id: 8,
        commit: tip.clone(),
        lane: Lane::Ui,
        family: "seeds".to_owned(),
        omitted: None,
        ticket: Some(TicketId::new("T.1").unwrap()),
        max_cpu_s: Some(1800),
        expires: Some(ignite_core::traits::Clock::now(f.clock.as_ref()).plus_seconds(3600.0)),
        matrix: None,
    };

    f.hub.script_audit_work(AuditReply {
        assigned: Some(job),
        ..AuditReply::default()
    });
    let verb = crate::idle::AuditVerb {
        idle: Arc::new(idle),
    };
    let run = |ticket| verb.run(&ctx, &super::request("audit", &["--nightly", ticket]));
    assert_ne!(run("T.2").exit, super::Exit::Success);
    assert!(f.hub.audit_work_requests().is_empty());
    let reply = run("T.1");
    assert_eq!(reply.exit, super::Exit::Success, "{}", reply.text);
    let requests = f.hub.audit_work_requests();
    let [
        AuditRequest::Nightly { ticket },
        AuditRequest::Finish(done),
        again,
    ] = requests.as_slice()
    else {
        panic!("unexpected nightly requests: {requests:?}");
    };
    assert_eq!(ticket.as_str(), "T.1");
    assert_eq!(again, &requests[0]);
    assert_eq!(done.id, 8);
    assert_eq!(done.outcome, Some(Outcome::Pass));
    assert!((done.cpu_s - 12.).abs() < 1e-8);
    let state = super::State::load(
        &verb
            .idle
            .settings
            .state
            .with_file_name(format!("nightly-{}.json", lease.tree)),
    )
    .unwrap();
    assert!(!state.batches.contains_key(&format!("audit:{tip}:seeds")));
}

struct FailingAndHangingLauncher {
    clock: Arc<ignite_core::fakes::FakeClock>,
    seeds: Arc<super::Seeds>,
    next_batches: Mutex<std::collections::VecDeque<Vec<String>>>,
    limits: Mutex<Vec<(String, Option<u64>)>>,
}

impl Launcher for FailingAndHangingLauncher {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.get(1).map(String::as_str) == Some("next") {
            let batch = self
                .next_batches
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_default();
            *self.seeds.next.lock().unwrap() = batch;
            return self.seeds.run(spec);
        }
        if spec.args.get(1).map(String::as_str) != Some("run") {
            return self.seeds.run(spec);
        }
        let check = spec.args[2].clone();
        self.clock.advance(7.);
        self.limits
            .lock()
            .unwrap()
            .push((check.clone(), spec.hang_limit_s));
        let results = spec
            .env
            .iter()
            .find(|(k, _)| k == crate::checks::adapters::RESULTS_ENV)
            .map(|(_, v)| std::path::PathBuf::from(v))
            .unwrap();
        match check.as_str() {
            "seeds:s0" => {
                std::fs::write(
                    results,
                    r#"{"check":"seeds:s0","outcome":"fail","output":"boom on s0"}"#,
                )
                .unwrap();
                RunResult {
                    exit: Some(1),
                    output: std::path::PathBuf::from("fail.log"),
                    usage: Usage {
                        cpu_s: 10.0,
                        ..Usage::default()
                    },
                    hung: false,
                }
            }
            "seeds:s1" => RunResult {
                exit: None,
                output: std::path::PathBuf::from("hung.log"),
                usage: Usage {
                    wall_s: spec.hang_limit_s.unwrap() as f64,
                    cpu_s: 20.0,
                    ..Usage::default()
                },
                hung: true,
            },
            "seeds:s2" => {
                std::fs::write(results, r#"{"check":"seeds:s2","outcome":"pass"}"#).unwrap();
                RunResult {
                    exit: Some(0),
                    output: std::path::PathBuf::from("pass.log"),
                    usage: Usage {
                        cpu_s: 5.0,
                        ..Usage::default()
                    },
                    hung: false,
                }
            }
            other => panic!("unexpected check {other}"),
        }
    }
}

#[test]
fn nightly_exploration_continues_past_a_failing_batch_and_a_timed_out_batch() {
    use crate::server::Verb;
    use ignite_core::explore::{Assignment, AuditReply, AuditRequest, Lane};
    use ignite_core::ids::TicketId;
    use ignite_core::protocol::Outcome;

    let f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let tip = trees.tip();
    let land = Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    ));

    let launcher = Arc::new(FailingAndHangingLauncher {
        clock: f.clock.clone(),
        seeds: f.seeds.clone(),
        next_batches: Mutex::new(std::collections::VecDeque::from([
            super::next_lines(&[
                r#"{"check": "seeds:s0", "inputs": ["src/**"]}"#,
                r#"{"check": "seeds:s1", "inputs": ["src/**"]}"#,
            ]),
            super::next_lines(&[r#"{"check": "seeds:s2", "inputs": ["src/**"]}"#]),
        ])),
        limits: Mutex::default(),
    });
    let mut ctx = f.ctx.clone();
    ctx.tree = Some(lease.tree.clone());
    ctx.launcher = launcher.clone();

    let mut idle = f.idle();
    idle.nightly_checkout(land);
    idle.rerun = Arc::new(NothingToBuild);
    let expires = ignite_core::traits::Clock::now(f.clock.as_ref()).plus_seconds(7200.0);
    for id in [11, 12, 13] {
        f.hub.script_audit_work(AuditReply {
            assigned: Some(Assignment {
                id,
                commit: tip.clone(),
                lane: Lane::Differential,
                family: "seeds".to_owned(),
                omitted: None,
                ticket: Some(TicketId::new("T.1").unwrap()),
                max_cpu_s: Some(1800),
                expires: Some(expires),
                matrix: None,
            }),
            ..AuditReply::default()
        });
        // Reply for the batch's `AuditRequest::Finish`.
        f.hub.script_audit_work(AuditReply::default());
    }

    let verb = crate::idle::AuditVerb {
        idle: Arc::new(idle),
    };
    let activity = crate::steps::global().begin(
        crate::steps::Kind::Verb("audit".to_owned()),
        crate::steps::Work::default(),
    );
    let steps = activity.subscribe();
    let entered = activity.enter();
    let reply = verb.run(&ctx, &super::request("audit", &["--nightly", "T.1"]));
    drop(entered);
    assert_eq!(reply.exit, super::Exit::Success, "{}", reply.text);
    let steps: Vec<String> = steps.try_iter().collect();
    assert!(
        steps
            .iter()
            .any(|step| step.contains("batch 1 of seeds: failures found: seeds:s0, ")),
        "{steps:?}"
    );
    assert!(
        reply.text.contains(
            "2 batches with a result (1 with failures: seeds:s0) used 35 CPU seconds"
        )
            && reply.text.contains(
                "1 run without a result used 20 CPU seconds (time limit before a result from seeds:s1), 55 CPU seconds charged total"
            )
            && reply.text.contains("1 assignment started with saved checks and took 7 seconds of wall time"),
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
    assert_eq!(finished.len(), 3, "expected all three batches to finish");
    assert_eq!(finished[0].id, 11);
    assert_eq!(finished[0].outcome, Some(Outcome::Fail));
    assert!((finished[0].cpu_s - 30.0).abs() < 1e-8);
    assert_eq!(finished[0].finds.len(), 1);
    assert_eq!(finished[0].finds[0].check.as_str(), "seeds:s0");
    assert_eq!(finished[1].id, 12);
    assert_eq!(finished[1].outcome, None);
    assert!((finished[1].cpu_s - 20.0).abs() < 1e-8);
    assert!(finished[1].finds.is_empty());
    assert_eq!(finished[2].id, 13);
    assert_eq!(finished[2].outcome, Some(Outcome::Pass));
    assert!((finished[2].cpu_s - 5.0).abs() < 1e-8);
    assert!(finished[2].finds.is_empty());

    // Batch 2 ran the single leftover check alone and received the full 1800s allowance.
    let limits = launcher.limits.lock().unwrap();
    let s1_limits: Vec<_> = limits
        .iter()
        .filter(|(c, _)| c == "seeds:s1")
        .map(|(_, l)| *l)
        .collect();
    assert_eq!(s1_limits.len(), 2);
    assert!(
        matches!(s1_limits[0], Some(895 | 900)),
        "batch 1 divided the cap across two workers: {s1_limits:?}"
    );
    assert_eq!(s1_limits[1], Some(1800));
}

#[path = "preempt_growing_tests.rs"]
mod growing;
#[path = "preempt_nightly_tests.rs"]
mod nightly_progress;
#[path = "preempt_sized_tests.rs"]
mod sized;
