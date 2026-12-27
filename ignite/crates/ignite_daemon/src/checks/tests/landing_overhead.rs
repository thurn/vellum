//! What a landing asks the hub on each pass, and what its records count as unexplained time.

use super::*;
use crate::checks::GateHistory;
use crate::land::env::GateTree;
use crate::steps::{Kind, Steps, Work};
use ignite_core::traits::Clock as _;

/// A history that notes each ledger of confirmed deletions it is asked for.
struct Ledgers(Arc<Mutex<Vec<String>>>);

impl CheckHistory for Ledgers {
    fn retired(&self, family: &str) -> Result<ignite_core::protocol::hub::retired::Page> {
        self.0.lock().unwrap().push(family.to_owned());
        Ok(ignite_core::protocol::hub::retired::Page::default())
    }

    fn states(&self, _: &BTreeSet<CheckName>) -> Result<BTreeMap<CheckName, CheckState>> {
        Ok(BTreeMap::new())
    }

    fn build_report(&self, _: &str) -> Result<ignite_core::protocol::builds::BuildReport> {
        Ok(ignite_core::protocol::builds::BuildReport::default())
    }

    fn fix_outcomes(&self, _: &str) -> Result<Vec<ignite_core::protocol::hub::CheckFix>> {
        Ok(Vec::new())
    }

    fn product_fixes(&self) -> Result<Vec<ignite_core::protocol::hub::CheckFix>> {
        Ok(Vec::new())
    }

    fn stats(&self, _: &str) -> Result<CheckStatsReply> {
        Err(Error::Io("not needed here".to_owned()))
    }
}

/// Four passes of a landing list one family. A cloud session's hub is about a second away, so
/// they read its ledger once, and again when it is ten minutes old. A machine near the hub asks
/// each time.
#[test]
fn the_passes_of_a_cloud_landing_read_each_ledger_once() {
    for (distant, first_passes, later) in [(true, 1, 2), (false, 4, 5)] {
        let mut world = world(MANIFEST, &["src/a.py"], FakeHistory::default());
        world.ctx.config.gate.family_shares = true;
        world.ctx.config.gate.zero_extra_builds = true;
        world.ctx.config.candidate.enabled = true;
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        world.ctx.clock = clock.clone();
        *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.to_owned();
        if distant {
            world.hub.set_distant();
        }
        let asked = Arc::new(Mutex::new(Vec::new()));
        let checks = Arc::new(Checks::new(
            world.checks.settings.clone(),
            ResultCache::new(
                ignite_store::local::open_in_memory().unwrap(),
                world.hub.clone(),
                world.ctx.machine.clone(),
                clock.clone(),
            ),
            Box::new(FakeTrees::new(&world.dir, &["src/a.py"])),
            Box::new(Ledgers(asked.clone())),
        ));
        let gate = ChecksGate { checks };
        let tree = GateTree {
            tree: TreeId::new("tree-01").unwrap(),
            path: world.dir.clone(),
        };
        let landing = RunOptions {
            stage: RunStage::Gate,
            ..ticket_options("land")
        };
        let history = Arc::new(GateHistory::default());
        let pass = || {
            let run = gate.run_family(&world.ctx, &tree, "unit", &landing, &history);
            assert!(run.passed(), "{run:?}");
        };
        for _ in 0..4 {
            pass();
        }
        assert_eq!(asked.lock().unwrap().len(), first_passes, "{asked:?}");
        clock.advance(600.0);
        pass();
        assert_eq!(asked.lock().unwrap().len(), later, "{asked:?}");
    }
}

/// The release family's checks and their builds have records of their own. A landing that ran
/// them for 100 seconds outside its gate recorded them once more as an unexplained step.
#[test]
fn the_release_familys_checks_are_not_time_that_no_record_explains() {
    let mut world = world(MANIFEST, &["src/a.py"], FakeHistory::default());
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    world.ctx.clock = clock.clone();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.to_owned();
    let running = clock.clone();
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || running.advance(100.0)));
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let land = Steps::new(clock.clone()).begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = land.enter();

    crate::steps::step("running the unit checks in tree-01");
    clock.advance(3.0);
    let options = ticket_options("land");
    let history = Arc::new(GateHistory::default());
    let run = gate.run_family(&world.ctx, &tree, "unit", &options, &history);

    assert!(run.passed(), "{run:?}");
    assert_eq!(clock.now(), Timestamp::EPOCH.plus_seconds(103.0));
    assert_eq!(land.waited_for("step"), Some(3.0));
}
