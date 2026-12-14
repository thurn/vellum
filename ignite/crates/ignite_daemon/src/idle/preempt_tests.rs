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
    idle.host = Box::new(JobTrees {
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
    idle.host = Box::new(JobTrees {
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

    let ran = idle.run_assignment(&ctx, &job).unwrap();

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
    idle.host = Box::new(JobTrees {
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

    let ran = idle.run_assignment(&ctx, &job).unwrap();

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
