//! What a landing asks the hub on each pass, and what its records count as unexplained time.

use super::*;
use crate::checks::GateHistory;
use crate::land::env::GateTree;
use crate::steps::{Kind, Steps, Work};
use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::VerdictKey;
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

struct CountedTrees {
    trees: FakeTrees,
    reads: Arc<Mutex<Vec<CargoScope>>>,
}

impl TreeSource for CountedTrees {
    fn tree_of(&self, cwd: &Path) -> Option<TreeId> {
        self.trees.tree_of(cwd)
    }

    fn path(&self, tree: &TreeId) -> Option<PathBuf> {
        self.trees.path(tree)
    }

    fn toolchain(&self, path: &Path) -> Result<Option<String>> {
        self.trees.toolchain(path)
    }

    fn tracked(&self, path: &Path) -> Result<Vec<String>> {
        self.trees.tracked(path)
    }

    fn crate_graph(
        &self,
        path: &Path,
        tracked: &[String],
        scope: &CargoScope,
    ) -> Result<CrateGraph> {
        self.reads.lock().unwrap().push(scope.clone());
        self.trees.crate_graph(path, tracked, scope)
    }

    fn head(&self, path: &Path) -> Result<Commit> {
        self.trees.head(path)
    }

    fn changes(&self, path: &Path, base: &str) -> Result<ignite_git::changed::WorktreeChanges> {
        self.trees.changes(path, base)
    }
}

/// A check runner that records the Cargo workspace scope of each tree open.
fn counted_checks(world: &World, changed: &[&str]) -> (Arc<Checks>, Arc<Mutex<Vec<CargoScope>>>) {
    let reads = Arc::new(Mutex::new(Vec::new()));
    let trees = CountedTrees {
        trees: FakeTrees::new(&world.dir, changed),
        reads: reads.clone(),
    };
    let checks = Arc::new(Checks::new(
        world.checks.settings.clone(),
        ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            world.hub.clone(),
            world.ctx.machine.clone(),
            world.ctx.clock.clone(),
        ),
        Box::new(trees),
        Box::<FakeHistory>::default(),
    ));
    (checks, reads)
}

#[test]
fn a_focused_retry_opens_the_check_tree_once() {
    use std::collections::HashSet;

    let world = world(MANIFEST, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.to_owned();
    let (checks, reads) = counted_checks(&world, &["src/a.py"]);
    let unit = checks.cargo_scope(&world.ctx, Some(&HashSet::from(["unit"])));
    assert_ne!(unit, checks.cargo_scope(&world.ctx, None));
    let gate = ChecksGate { checks };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let options = RunOptions {
        stage: RunStage::Gate,
        ..ticket_options("land")
    };

    let run = gate.recheck(&world.ctx, &tree, &[name("unit:a")], &options);

    assert_eq!(run.outcomes, [(name("unit:a"), Outcome::Pass)]);
    assert_eq!(*reads.lock().unwrap(), [unit]);
}

/// A replay that owes one family opens only that family's Cargo workspaces. An unchanged
/// check already carried by the replay needs no preparation. When an input changes, the
/// replay hashes it again and gets the new answer.
#[test]
fn replay_prepares_only_the_families_that_still_owe_a_verdict() {
    use crate::land::{both_sides::Sides, stale::ReadPaths};
    use std::collections::HashSet;

    let world = world(MANIFEST, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.to_owned();
    let (checks, reads) = counted_checks(&world, &["src/a.py"]);
    let unit = checks.cargo_scope(&world.ctx, Some(&HashSet::from(["unit"])));
    assert_ne!(unit, checks.cargo_scope(&world.ctx, None));
    let gate = ChecksGate { checks };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let check = name("unit:a");
    let replay = |skip: &HashSet<CheckName>| {
        gate.run_replay(
            &world.ctx,
            &tree,
            std::slice::from_ref(&check),
            &[],
            &Sides::default(),
            skip,
            &ticket_options("replay"),
            &ReadPaths::default(),
        )
    };

    assert_eq!(replay(&HashSet::new())[0].outcome, Outcome::Pass);
    assert!(replay(&HashSet::from([check.clone()])).is_empty());
    assert_eq!(
        reads.lock().unwrap().as_slice(),
        std::slice::from_ref(&unit)
    );

    let head = Commit::new("abc1234").unwrap();
    let key = VerdictKey {
        tree: "replayed-tree".into(),
        base: Commit::new("ba5e123").unwrap(),
        settings: "settings".into(),
    };
    let gated = GateRun {
        scoped: vec!["unit".into()],
        ..GateRun::default()
    };
    gate.remember(&world.ctx, &tree, key.clone(), head, &gated)
        .unwrap();
    assert_eq!(gate.verdict(&world.ctx, &key).unwrap().families, ["unit"]);
    assert_eq!(
        reads.lock().unwrap().as_slice(),
        std::slice::from_ref(&unit)
    );

    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("fail")]);
    assert_eq!(replay(&HashSet::new())[0].outcome, Outcome::Fail);
    assert_eq!(*reads.lock().unwrap(), [unit.clone(), unit]);
}

#[test]
fn replay_families_share_current_regressions_but_the_next_pass_reads_again() {
    use crate::land::{both_sides::Sides, stale::ReadPaths};
    use crate::testhub::SpyHub;
    use ignite_core::protocol::hub::OpenRegression;

    let family = r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister --{stage}"
run = "runner {checks}"
inputs = ["src"]
"#;
    let mut world = world(
        &format!("{family}{}", family.replace("family.unit", "family.other")),
        &["src/a.py"],
        FakeHistory::default(),
    );
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    world.hub.set_open_regressions(vec![]);
    let requests = Arc::new(AtomicU64::default());
    let counted = requests.clone();
    world.ctx.hub = Arc::new(SpyHub::new(world.hub.clone()).spying(move |method| {
        if method == "open_regressions" {
            counted.fetch_add(1, Ordering::Relaxed);
        }
    }));
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"unit:a\"}\n{\"check\":\"other:a\"}".to_owned();
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let pass = || {
        let verdicts = gate.run_replay(
            &world.ctx,
            &tree,
            &[name("unit:a"), name("other:a")],
            &[],
            &Sides::default(),
            &std::collections::HashSet::new(),
            &ticket_options("replay"),
            &ReadPaths::default(),
        );
        assert_eq!(verdicts.len(), 2, "{verdicts:?}");
        assert!(
            verdicts
                .iter()
                .all(|verdict| verdict.outcome == Outcome::Pass)
        );
    };
    pass();
    assert_eq!(requests.load(Ordering::Relaxed), 1);
    assert_eq!(world.launcher.histories.lock().unwrap().len(), 2);

    world.hub.set_open_regressions(vec![OpenRegression {
        check: name("unit:a"),
        ticket: TicketId::new("tk.7").unwrap(),
        off: true,
        retiring: false,
    }]);
    pass();
    assert_eq!(requests.load(Ordering::Relaxed), 2);
    let histories = world.launcher.histories.lock().unwrap();
    assert_eq!(histories.len(), 3, "{histories:?}");
    assert_eq!(histories[2]["required"], serde_json::json!(["unit:a"]));
}
