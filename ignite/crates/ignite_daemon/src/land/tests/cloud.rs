//! A landing in a cloud container, whose one tree is its checkout: the real git, the real trees
//! (`Trees` of a checkout alone) and `CloudLandTrees`, with the fake hub and gate. Such a
//! landing has no landing tree, so it borrows the checkout for the checks that run at another
//! commit than the one the checkout holds, and the checkout must come back on the ticket's
//! branch, clean.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::config::{Config, LandMode};
use ignite_core::fakes::{FakeBuilds, FakeClock, FakeHub, FakeLauncher};
use ignite_core::ids::{MachineId, SessionId, TreeId};
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::time::Timestamp;
use ignite_git::{GitCli, refs};

use super::fakes::{CacheGate, LeaseHub};
use super::{LandVerb, Landing, Records};
use crate::cloud_save::{CloudSaver, SavingVerb};
use crate::cloud_trees::CloudLandTrees;
use crate::hubclient::tests::FakeHttpHub;
use crate::land::env::{LandTrees, MachineTrees};
use crate::server::{Context, Verb};
use crate::trees::TreeLease;
use crate::trees::tests::{Fixture, git, refuse_remote};

mod retry;
mod snapshot;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

/// A container: a checkout holding the ticket's branch, and a landing over it.
struct Container {
    f: Fixture,
    lease: TreeLease,
    ctx: Context,
    hub: Arc<LeaseHub>,
    gate: Arc<CacheGate>,
    land: Arc<CloudLandTrees>,
    landing: Arc<Landing>,
    records: PathBuf,
}

impl Drop for Container {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.records);
    }
}

impl Container {
    /// Leases the checkout to `T.1` at the fixture's tip. The fixture's `main` is the
    /// integration branch.
    fn new(f: Fixture, checks: Vec<(&'static str, Vec<&'static str>)>) -> Container {
        let lease = f.lease("T.1", false);
        Self::from_lease(f, lease, checks)
    }

    fn from_lease(
        f: Fixture,
        lease: TreeLease,
        checks: Vec<(&'static str, Vec<&'static str>)>,
    ) -> Container {
        let mut config = Config::parse(
            "ignite.toml",
            r#"
            [repository]
            remote = "origin"
            staging = "main"
            master = "master"
            trees = "trees"
            checks = "checks"
            [hub]
            url = "http://localhost:1"
            project = "test"
            [gate]
            threshold = 0.004
            cap = 400
            [machine.local]
            ticket_trees = 1
            landing_trees = 0
            "#,
        )
        .unwrap();
        config.land.recheck_on_overlap = Vec::new();
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let hub = Arc::new(LeaseHub {
            hub: FakeHub::default(),
            pending_stack: Mutex::default(),
            clock: clock.clone(),
            gate_reader: Mutex::default(),
            regression_db: Mutex::new(Some(ignite_store::hub::open_in_memory().unwrap())),
            comparison_db: Mutex::default(),
            protection_db: Mutex::default(),
            protection_asks: Mutex::default(),
            leases: Mutex::new(HashMap::new()),
            acquired: Mutex::default(),
            position: Mutex::default(),
            left: Mutex::default(),
            released: Mutex::default(),
            acquire_hook: Mutex::default(),
            unanswered: Mutex::default(),
            landed_down: AtomicBool::new(false),
            landed_conflict: Mutex::new(None),
            landed_attempts: Mutex::default(),
            landing_regression_down: AtomicBool::new(false),
            cloud_baselines: Mutex::new(None),
            baseline_reports: Mutex::default(),
            fleet_answer: Mutex::default(),
            verifies_superseded: AtomicBool::new(false),
            attribution_status_down: AtomicBool::new(false),
            steal_after_acquire: AtomicBool::new(false),
            moves_to: Mutex::new(None),
            emergency_down: AtomicBool::new(false),
            restored: Mutex::default(),
            restore_conflicts: Mutex::default(),
        });
        let gate = Arc::new(CacheGate {
            checks,
            ..CacheGate::default()
        });
        let land = Arc::new(CloudLandTrees::new(MachineTrees {
            trees: f.trees.clone(),
        }));
        let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let records = ignite_core::test_files::temp_dir()
            .join(format!("ignite-land-cloud-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&records);
        let pause_clock = clock.clone();
        let landing = Arc::new(Landing {
            trees: land.clone(),
            gate: gate.clone(),
            records: Records::new(&records),
            express: None,
            format: None,
            pause: Arc::new(move |seconds| pause_clock.advance(seconds)),
            emergency_db: None,
        });
        let ctx = Context {
            config,
            repo: f.repo.clone(),
            machine: MachineId::new("m-1").unwrap(),
            clock,
            hub: hub.clone(),
            git: Arc::new(GitCli {
                repo: f.repo.clone(),
                remote: "origin".to_owned(),
            }),
            launcher: Arc::new(FakeLauncher::default()),
            builds: Arc::new(FakeBuilds::default()),
            session: None,
            tree: None,
        };
        Container {
            f,
            lease,
            ctx,
            hub,
            gate,
            land,
            landing,
            records,
        }
    }

    fn land(&self) -> Reply {
        self.run_land(&LandVerb {
            landing: self.landing.clone(),
        })
    }

    fn run_land(&self, verb: &dyn Verb) -> Reply {
        let session = SessionId::new("local_T_1").unwrap();
        let req = Request {
            verb: "land".to_owned(),
            args: vec!["-m".to_owned(), "the note".to_owned()],
            cwd: self.lease.path.clone(),
            session: Some(session.clone()),
            wait_s: 1,
            pid: None,
        };
        let mut ctx = self.ctx.clone();
        ctx.session = Some(session);
        ctx.tree = Some(TreeId::new(self.lease.tree.as_str()).unwrap());
        verb.run(&ctx, &req)
    }

    /// The checkout is on the ticket's branch at `head`, with no edits, and no longer lent.
    fn assert_back_on_branch(&self, head: &ignite_core::ids::Commit) {
        let path = &self.lease.path;
        assert_eq!(
            refs::branch(path).unwrap().as_deref(),
            Some(self.lease.branch.as_str())
        );
        assert_eq!(&refs::head(path).unwrap(), head);
        assert_eq!(self.land.uncommitted(path).unwrap(), Vec::<String>::new());
        assert!(self.land.lent.lock().unwrap().is_none());
    }
}

/// A landing by verdict whose replay overlaps the commits landed since: the recheck runs in the
/// lent checkout and the landing pushes.
#[test]
fn an_overlapping_replay_is_rechecked_in_the_lent_checkout_and_pushed() {
    let mut f = Fixture::checkout_only(1);
    f.land_other(&[("a.txt", "top\nseparator\nbottom\n")], "the base");
    let mut container = Container::new(f, vec![("unit:a", vec!["a.txt"])]);
    container.ctx.config.land.mode = LandMode::Verdict;
    container.ctx.config.land.recheck_on_overlap = vec!["unit:a".parse().unwrap()];
    let path = container.lease.path.clone();
    let head = Fixture::edit(
        &path,
        &[("a.txt", "top\nextra top\nseparator\nbottom\n")],
        "the ticket's edit",
    );
    let other = container.f.land_other(
        &[("a.txt", "top\nseparator\nextra bottom\nbottom\n")],
        "another landing",
    );

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("recheck"), "{}", reply.text);
    // The recheck ran at the replay, in the checkout.
    let runs = container.gate.checks_runs.lock().unwrap().clone();
    assert!(runs.iter().any(|(tree, _)| *tree == path), "{runs:?}");
    // The push put the replayed commit on top of the other landing's commit.
    let pushed = container.ctx.git.tip("main").unwrap();
    assert_ne!(pushed, other);
    assert!(container.ctx.git.is_ancestor(&other, &pushed).unwrap());
    assert_eq!(container.hub.hub.landings().len(), 1);
    // A landing by verdict replays without checking anything out, so the branch is as it was.
    container.assert_back_on_branch(&head);
}

/// A gate whose check fails at the rebased commit: the baseline at the tip runs in the lent
/// checkout, finds the check failing there too, and the landing lands with it known to fail.
#[test]
fn a_failing_check_is_compared_with_the_tip_in_the_lent_checkout() {
    let mut f = Fixture::checkout_only(1);
    f.land_other(&[("b.txt", "broken\n")], "break b");
    let container = Container::new(f, vec![("unit:both", vec!["a.txt", "b.txt"])]);
    container
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", "b.txt", "broken\n"));
    let path = container.lease.path.clone();
    Fixture::edit(&path, &[("a.txt", "mine\n")], "the ticket's edit");

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("they fail without this change too: unit:both"),
        "{}",
        reply.text
    );
    let regressions = container.ctx.hub.open_regressions().unwrap();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    assert_eq!(regressions[0].check.as_str(), "unit:both");
    let runs = container.gate.checks_runs.lock().unwrap().clone();
    assert_eq!(runs, [(path.clone(), vec!["unit:both".to_owned()])]);
    // The branch was rebased onto the tip and pushed as it stood.
    let pushed = container.ctx.git.tip("main").unwrap();
    container.assert_back_on_branch(&pushed);
}

/// Waiting for optional history must not turn a failing required check into a pass.
#[test]
fn a_refused_cloud_gate_keeps_its_hub_wait_and_does_not_push() {
    use crate::steps::{Kind, Steps, Work, waiting};

    let container = Container::new(Fixture::checkout_only(1), vec![("unit:a", vec!["a.txt"])]);
    let head = Fixture::edit(&container.lease.path, &[("a.txt", "broken\n")], "break a");
    let tip = container.ctx.git.tip("main").unwrap();
    container
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:a", "a.txt", "broken\n"));
    let clock = container.hub.clock.clone();
    let land = Steps::new(clock.clone()).begin(Kind::Verb("land".into()), Work::default());
    let _entered = land.enter();
    container
        .gate
        .hooks
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            {
                let _wait = waiting("the hub for check history (unit)");
                clock.advance(20.0);
            }
            clock.advance(50.0);
        }));

    let reply = container.land();
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(container.ctx.git.tip("main").unwrap(), tip);
    assert!(container.hub.hub.landings().is_empty());
    container.assert_back_on_branch(&head);
    let snapshot = land.test_snapshot();
    let waits = &snapshot.intervals["hub"];
    assert_eq!(waits.len(), 1);
    assert_eq!(waits[0].at, Timestamp::EPOCH.plus_seconds(20.0));
    assert_eq!(waits[0].started, Timestamp::EPOCH);
}

#[test]
fn a_required_hub_read_failure_stops_cloud_publication() {
    let container = Container::new(Fixture::checkout_only(1), vec![("unit:a", vec!["a.txt"])]);
    let head = Fixture::edit(&container.lease.path, &[("a.txt", "changed\n")], "change a");
    let tip = container.ctx.git.tip("main").unwrap();
    let hub = Arc::clone(&container.hub);
    container
        .gate
        .hooks
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            hub.emergency_down.store(true, Ordering::SeqCst);
        }));

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert_eq!(container.ctx.git.tip("main").unwrap(), tip);
    assert!(container.hub.hub.landings().is_empty());
    container.assert_back_on_branch(&head);
}

/// The cloud parent owns the readings while its child pushes. A second delivery must still
/// describe the original gate even after both activities are gone.
#[test]
fn a_cloud_push_keeps_the_host_sample_for_a_delivery_retry() {
    use crate::steps::{Activity, Kind, Steps, StopKeeper, Work};
    use ignite_core::protocol::host::RefuseStopReply;

    struct Parent(Arc<Activity>);
    impl StopKeeper for Parent {
        fn refuse_stop(&self, reason: &str) -> RefuseStopReply {
            self.0.refuse_with_sample(reason)
        }

        fn allow_stop(&self) {
            self.0.allow_stop();
        }
    }

    let world = super::world();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.hub.landed_down.store(true, Ordering::SeqCst);
    let parent = Steps::new(world.clock.clone());
    parent.measure_disk(|| Some(123));
    let land = Kind::Verb("land".to_owned());
    let activity = parent.begin(land.clone(), Work::default());
    activity.set_step("building");
    world.clock.advance(298.0);
    let child = Steps::new(world.clock.clone()).begin(land, Work::default());
    child.keep_stop_with(Arc::new(Parent(activity)));
    let entered = child.enter();
    world.clock.advance(216.0);
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    drop(entered);
    drop(child);
    world.clock.advance(900.0);
    world.hub.landed_down.store(false, Ordering::SeqCst);
    world
        .landing
        .deliver_pending(&world.ctx, |_, _| unreachable!(), || Ok(None));
    let landed = world.landings();
    let sample = landed[0].cloud_gate.as_ref().unwrap();
    assert_eq!(sample.min_free_bytes, Some(123));
    assert_eq!(sample.at.millis() - sample.started.millis(), 514_000);
}

#[test]
fn a_cloud_gate_proves_the_held_checks_on_the_pushed_inputs() {
    let mut container = Container::new(
        Fixture::checkout_only(1),
        vec![("unit:a", vec!["a.txt"]), ("unit:b", vec!["b.txt"])],
    );
    container.ctx.config.land.mode = LandMode::Verdict;
    *container.hub.regression_db.lock().unwrap() = None;
    container.hub.hub.set_open_regressions(
        ["unit:a", "unit:b"]
            .map(|name| ignite_core::protocol::hub::OpenRegression {
                ticket: "T.1".parse().unwrap(),
                check: name.parse().unwrap(),
                off: true,
                retiring: false,
            })
            .to_vec(),
    );
    let path = &container.lease.path;
    Fixture::edit(path, &[("a.txt", "the fix")], "fix");
    container
        .f
        .land_other(&[("b.txt", "changed input")], "another landing");
    let reply = container.land();
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let landed = &container.hub.hub.landings()[0];
    // The gate ran on the ticket's base, and the held checks again on the pushed commit.
    assert!(landed.work.gated_base.is_some());
    assert_eq!(container.gate.judged.lock().unwrap().len(), 2);
    assert_eq!(landed.switch_on.len(), 2);
    assert_eq!(landed.work.replay_passes.len(), 2);
    let pushed = landed.work.commits.last().unwrap();
    crate::trees::tests::git(path, &["checkout", "--detach", pushed.as_str()]);
    for (name, file) in [("unit:a", "a.txt"), ("unit:b", "b.txt")] {
        let expected = super::fakes::key(&container.ctx, path, name, &[file]);
        assert!(landed.work.replay_passes.contains(&expected));
    }
}

#[test]
fn a_gate_on_staging_restores_without_a_push() {
    use ignite_core::traits::Hub;
    let container = Container::new(Fixture::checkout_only(1), vec![("unit:a", vec!["a.txt"])]);
    *container.hub.regression_db.lock().unwrap() = None;
    container
        .hub
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            ticket: "T.1".parse().unwrap(),
            check: "unit:a".parse().unwrap(),
            off: true,
            retiring: false,
        }]);
    let reply = container.land();
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!container.hub.open_regressions().unwrap()[0].off);
    assert!(container.hub.hub.landings().is_empty());
}

#[test]
fn a_gate_on_staging_carries_over_when_an_unrelated_landing_moves_staging() {
    use ignite_core::traits::Hub;
    let container = Container::new(Fixture::checkout_only(1), vec![("unit:a", vec!["a.txt"])]);
    *container.hub.regression_db.lock().unwrap() = None;
    container
        .hub
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            ticket: "T.1".parse().unwrap(),
            check: "unit:a".parse().unwrap(),
            off: true,
            retiring: false,
        }]);
    let land_other = container.f.land_other_hook();
    container
        .hub
        .restore_conflicts
        .lock()
        .unwrap()
        .push_back("the gate ran on an unaccepted staging commit. Run ignite land again".into());
    container
        .gate
        .hooks
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            land_other(&[("other.txt", "unrelated")], "unrelated landing");
        }));
    let reply = container.land();
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!container.hub.open_regressions().unwrap()[0].off);
    assert!(container.hub.hub.landings().is_empty());
    assert_eq!(
        *container.gate.passes.lock().unwrap(),
        vec![vec!["unit:a".to_owned()], Vec::new()]
    );
}

#[test]
fn a_gate_on_staging_reruns_when_staging_touches_a_held_check_input() {
    use ignite_core::traits::Hub;
    let container = Container::new(Fixture::checkout_only(1), vec![("unit:a", vec!["a.txt"])]);
    *container.hub.regression_db.lock().unwrap() = None;
    container
        .hub
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            ticket: "T.1".parse().unwrap(),
            check: "unit:a".parse().unwrap(),
            off: true,
            retiring: false,
        }]);
    let land_other = container.f.land_other_hook();
    container
        .hub
        .restore_conflicts
        .lock()
        .unwrap()
        .push_back("the gate ran on an unaccepted staging commit. Run ignite land again".into());
    container
        .gate
        .hooks
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            land_other(&[("a.txt", "changed input")], "related landing");
        }));
    let reply = container.land();
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!container.hub.open_regressions().unwrap()[0].off);
    assert!(container.hub.hub.landings().is_empty());
    assert_eq!(container.gate.judged.lock().unwrap().len(), 2);
}

/// A change to Ignite's own source lands from a container through the gate on the exact tip.
/// Another machine tries to land during each of its passes: the first two lose the tip, and the
/// third holds the lease, so it lands from the checkout.
#[test]
fn a_cloud_ignite_landing_takes_its_turn_in_the_checkout() {
    const MINE: &str = "ignite/crates/ignite_core/src/a.rs";
    const THEIRS: &str = "ignite/crates/ignite_core/src/b.rs";
    let mut container = Container::new(
        Fixture::checkout_only(1),
        vec![("rel:smoke", vec![MINE, THEIRS]), ("src:all", vec![MINE])],
    );
    container.ctx.config.land.mode = LandMode::Verdict;
    container.ctx.config.repository.release_family = Some("rel".to_owned());
    let path = container.lease.path.clone();
    Fixture::edit(&path, &[(MINE, "mine\n")], "the ticket's edit");
    let tries = Arc::new(Mutex::new(Vec::new()));
    for text in ["one\n", "two\n", "three\n"] {
        let land_other = container.f.land_other_hook();
        let (hub, slot) = (container.hub.clone(), tries.clone());
        let mut hooks = container.gate.hooks.lock().unwrap();
        hooks.push_back(Box::new(move || {
            let landed = hub.other_takes("main", || {
                land_other(&[(THEIRS, text)], "another landing");
            });
            slot.lock().unwrap().push(landed);
        }));
    }

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*tries.lock().unwrap(), [true, true, false]);
    let judged = container.gate.judged.lock().unwrap().clone();
    let families: Vec<_> = judged.into_iter().map(|(_, families)| families).collect();
    assert_eq!(families, [vec!["rel", "src"], vec!["rel"], vec!["rel"]]);
    assert_eq!(container.hub.turns_taken(), 1);
    assert_eq!(container.hub.holder("main"), None);
    let pushed = container.ctx.git.tip("main").unwrap();
    container.assert_back_on_branch(&pushed);
}

/// A replay's recheck compiles a file that landed since the change's base, and the pass loses
/// to a landing that does not touch the file. The next pass finds the file unwritten since, so
/// Cargo, which compares modification times, does not compile it again.
#[test]
fn a_later_pass_does_not_build_again_what_no_landing_changed() {
    let mut container = Container::new(
        Fixture::checkout_only(1),
        vec![("unit:a", vec!["a.txt", "lib.txt"])],
    );
    container.ctx.config.land.mode = LandMode::Verdict;
    container.ctx.config.land.recheck_builds = true;
    container.gate.builds.lock().unwrap().push("unit");
    let path = container.lease.path.clone();
    let head = Fixture::edit(&path, &[("a.txt", "mine\n")], "the ticket's edit");
    container
        .f
        .land_other(&[("lib.txt", "landed since the base\n")], "a library");
    let land_other = container.f.land_other_hook();
    // The library's modification time at each pass's build.
    let built = Arc::new(Mutex::new(Vec::new()));
    let slot = built.clone();
    container.gate.during_recheck(move || {
        let library = std::fs::metadata(path.join("lib.txt")).unwrap();
        let mut built = slot.lock().unwrap();
        built.push(library.modified().unwrap());
        if built.len() == 1 {
            land_other(&[("other.txt", "unrelated\n")], "another landing");
        }
    });

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let built = built.lock().unwrap().clone();
    assert_eq!(built.len(), 2, "{}", reply.text);
    assert_eq!(
        built[0], built[1],
        "the second pass wrote the library again"
    );
    container.assert_back_on_branch(&head);
}

/// A container whose ticket has one commit to land, and that commit.
fn with_an_edit() -> (Container, ignite_core::ids::Commit) {
    let f = Fixture::checkout_only(1);
    let container = Container::new(f, vec![("unit:a", vec!["a.txt"])]);
    let head = Fixture::edit(
        &container.lease.path,
        &[("a.txt", "mine\n")],
        "the ticket's edit",
    );
    (container, head)
}

#[test]
fn a_refused_first_read_saves_work_for_an_eligible_checkout() {
    let (mut container, head) = with_an_edit();
    container.ctx.machine = MachineId::new("cloud-refused").unwrap();
    let remote = git(&container.f.repo, &["remote", "get-url", "origin"]);
    let eligible = Fixture::checkout_only(1);
    git(
        &eligible.repo,
        &["remote", "set-url", "origin", remote.trim()],
    );
    let staging = refs::remote_tip(&eligible.repo, "origin", "main").unwrap();
    refs::remote_tip(&eligible.repo, "origin", "master").unwrap();

    let ticket = "T.1".parse().unwrap();
    let saved_branch = container.f.trees.config().save_branch(&ticket);
    let hub_checkout = eligible.repo.clone();
    let hub_branch = saved_branch.clone();
    let hub = FakeHttpHub::start_bytes(move |method, url, body| {
        assert_eq!((method, url), ("PUT", "/cloud/v1/bundle"));
        let file = hub_checkout.join(".git/saved.bundle");
        std::fs::write(&file, body).unwrap();
        ignite_git::bundle::push(&hub_checkout, &file, "origin", &hub_branch).unwrap();
        let reply = ignite_core::protocol::cloud::BundleStored {
            saved: hub_branch.clone(),
            bytes: body.len() as u64,
        };
        (200, serde_json::to_string(&reply).unwrap())
    });
    let saver = Arc::new(CloudSaver {
        trees: container.f.trees.clone(),
        hub: Arc::new(crate::cloud::tests::cloud_hub_for(hub.port, ticket)),
        staging: "main".to_owned(),
        scratch: container.records.join("bundles"),
    });
    let land = SavingVerb::wrap(
        Box::new(LandVerb {
            landing: container.landing.clone(),
        }),
        &saver,
    );
    refuse_remote(&container.f.repo, "Permission denied (publickey).");

    let reply = container.run_land(land.as_ref());

    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert!(
        reply.text.contains("access to the remote was refused"),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("before this pass ran any check"),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("ignite release -m"), "{}", reply.text);
    assert!(!reply.text.contains("--needs"), "{}", reply.text);
    assert!(container.gate.passes.lock().unwrap().is_empty());
    assert!(container.hub.leases.lock().unwrap().is_empty());
    assert!(container.hub.hub.landings().is_empty());
    container.assert_back_on_branch(&head);
    assert_eq!(
        std::fs::read_to_string(container.f.repo.join(".git/refused-remote")).unwrap(),
        "attempt\n"
    );
    assert_eq!(hub.seen().len(), 1);
    assert_eq!(
        refs::remote_tip(&eligible.repo, "origin", "main").unwrap(),
        staging
    );

    let recovered_head = refs::remote_tip(&eligible.repo, "origin", &saved_branch).unwrap();
    assert_eq!(recovered_head, head);
    let lease = eligible.lease_at("T.1", staging, recovered_head);
    let eligible = Container::from_lease(eligible, lease, vec![("unit:a", vec!["a.txt"])]);
    let resumed = eligible.land();

    assert_eq!(resumed.exit, Exit::Success, "{}", resumed.text);
    assert_eq!(eligible.ctx.git.tip("main").unwrap(), head);
    assert_eq!(eligible.hub.hub.landings().len(), 1);
}

#[test]
fn access_lost_during_the_gate_keeps_the_commits_and_frees_the_lease() {
    let (container, head) = with_an_edit();
    let repo = container.f.repo.clone();
    container
        .gate
        .hooks
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            refuse_remote(&repo, "Permission denied (publickey).");
        }));

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert!(
        reply.text.contains("after the checks, before the push"),
        "{}",
        reply.text
    );
    assert_eq!(container.gate.passes.lock().unwrap().len(), 1);
    assert!(container.hub.leases.lock().unwrap().is_empty());
    assert!(container.hub.hub.landings().is_empty());
    container.assert_back_on_branch(&head);
}

#[test]
fn a_network_failure_is_not_reported_as_refused_access() {
    let (container, _) = with_an_edit();
    refuse_remote(&container.f.repo, "Connection timed out");

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert!(reply.text.starts_with("offline"), "{}", reply.text);
    assert!(!reply.text.contains("refused"), "{}", reply.text);
}

#[test]
fn cloud_older_base_gate_skips_comparison_when_open_regression_holds_check_at_tip() {
    let mut f = Fixture::checkout_only(1);
    f.land_other(&[("b.txt", "broken\n")], "break b");
    let mut container = Container::new(f, vec![("unit:both", vec!["a.txt", "b.txt"])]);
    *container.hub.comparison_db.lock().unwrap() =
        Some(ignite_store::hub::open_in_memory().unwrap());
    container
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", "b.txt", "broken\n"));
    Fixture::edit(&container.lease.path, &[("a.txt", "mine\n")], "ticket edit");
    container
        .f
        .land_other(&[("c.txt", "later\n")], "advance staging");
    let tip = container.ctx.git.tip("main").unwrap();
    {
        let db = container.hub.comparison_db.lock().unwrap();
        let conn = db.as_ref().unwrap();
        conn.execute(
            "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version)
             VALUES ('Trepair', 'Regression', 'open', 'x', 't', 'x', 0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             VALUES ('unit:both', 'Trepair', ?1, ?1, 'open')",
            [tip.as_str()],
        )
        .unwrap();
    }

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("Trepair"), "{}", reply.text);
    assert!(
        container.gate.checks_runs.lock().unwrap().is_empty(),
        "zero base-comparison or replay runs"
    );
}
