//! A machine's `tip_families`: the families it lists, builds and runs in tip rounds. A family
//! left out is keyed from the listing another machine kept at the hub, and nothing is built
//! for it here.

use super::*;

use crate::tip::ListingPhase;

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

/// The `lister <family>` commands that listed `family`.
fn lists(world: &World, family: &str) -> Vec<Vec<String>> {
    world
        .launcher
        .commands("lister")
        .into_iter()
        .filter(|args| args.get(1).is_some_and(|f| f == family))
        .collect()
}

/// A slow Windows machine that verified every family in tip rounds built the products of
/// portable families whose checks the Macs had already claimed. With `tip_families` naming
/// only its Windows family, it lists and builds nothing for `rust`, and still keys `rust`'s
/// checks from the Mac's kept listing so that the round knows what must pass.
#[test]
fn a_family_left_out_of_tip_families_is_never_listed_or_built_in_a_tip_round() {
    let manifest = r#"
[product.binary]
build = "builder"
inputs = ["src"]
outputs = ["out"]

[family.rust]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["binary"]
builds = true
list = "lister rust"
run = "runner {checks}"
inputs = ["src"]

[family.win]
kind = "regression"
adapter = "jsonl"
platforms = ["windows"]
list = "lister win"
run = "runner {checks}"
inputs = ["src"]
"#;
    let world = world(manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"rust:a\"}\n{\"check\": \"win:w\"}\n".to_owned();
    let mut windows = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        FakeTrees::new(&world.dir, &[]),
    );
    let settings = &mut Arc::get_mut(&mut windows).unwrap().settings;
    settings.os = Os::Windows;
    settings.tip_families = Some(vec!["win".to_owned()]);

    // Before any machine has listed `rust`, the round waits for its listing.
    let cold = windows.regression_checks(&world.ctx, &tree()).unwrap();
    assert!(world.builds.requests().is_empty(), "nothing was built");
    assert!(lists(&world, "rust").is_empty());
    assert_eq!(lists(&world, "win").len(), 1);
    let checks: Vec<(&str, bool)> = cold
        .checks
        .iter()
        .map(|c| (c.check.as_str(), c.runnable))
        .collect();
    assert_eq!(checks, [("win:w", true)]);
    assert_eq!(cold.unlisted.len(), 1, "{:?}", cold.unlisted);
    assert_eq!(
        cold.unlisted[0].name,
        CheckName::new("rust:listing").unwrap()
    );
    assert!(!cold.unlisted[0].reportable);

    // The Mac lists `rust`, building its product, and keeps the listing at the hub.
    let mac = world.checks.regression_checks(&world.ctx, &tree()).unwrap();
    let mac_rust = mac.checks.iter().find(|c| c.family == "rust").unwrap();
    let builds = world.builds.requests().len();
    assert!(builds > 0);
    let rust_lists = lists(&world, "rust").len();

    let build_phase = windows
        .regression_checks_for(
            &world.ctx,
            &tree(),
            ListingPhase::Build,
            ignite_core::protocol::Class::Tip,
        )
        .unwrap();
    assert!(build_phase.checks.is_empty(), "{:?}", build_phase.checks);
    assert!(
        build_phase.unlisted.is_empty(),
        "{:?}",
        build_phase.unlisted
    );
    let warm = windows.regression_checks(&world.ctx, &tree()).unwrap();
    assert!(warm.unlisted.is_empty(), "{:?}", warm.unlisted);
    let rust = warm.checks.iter().find(|c| c.family == "rust").unwrap();
    assert_eq!(rust.key, mac_rust.key);
    assert!(!rust.runnable);
    assert_eq!(
        world.builds.requests().len(),
        builds,
        "Windows built nothing"
    );
    assert_eq!(lists(&world, "rust").len(), rust_lists);
}

/// Tip verification lists every family again on each round while a commit waits. A
/// machine-relative family (the frame counts) was listed afresh on each one to observe the
/// machine's calibration, and its listing needs the client build: in a landing tree that idle
/// work had moved to another commit in between, each round rebuilt the client, eight times for
/// one commit. The listing this daemon made at the commit is used again instead, so neither
/// family that needs the product asks for it on the second round, and new inputs list it again.
#[test]
fn a_machine_relative_family_is_listed_and_built_once_per_commit_in_tip_rounds() {
    let manifest = r#"
[product.binary]
build = "builder"
inputs = ["src"]
outputs = ["out"]

[family.meter]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
machine_relative = true
needs = ["binary"]
list = "lister meter"
run = "runner {checks}"
inputs = ["src"]

[family.frames]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
needs = ["binary"]
list = "lister frames"
run = "runner {checks}"
inputs = ["src"]
"#;
    let world = world(manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"meter:a\", \"digest\": \"calibration-1\"}\n{\"check\": \"frames:a\"}\n"
            .to_owned();
    let round = || world.checks.regression_checks(&world.ctx, &tree()).unwrap();

    let first = round();
    assert!(first.unlisted.is_empty(), "{:?}", first.unlisted);
    assert_eq!(first.checks.len(), 2);
    assert_eq!(lists(&world, "meter").len(), 1);
    let builds = world.builds.requests().len();
    assert!(builds > 0);

    let second = round();
    assert_eq!(second.checks, first.checks);
    assert_eq!(lists(&world, "meter").len(), 1, "listed once at the commit");
    assert_eq!(lists(&world, "frames").len(), 1);
    assert_eq!(world.builds.requests().len(), builds, "nothing was built");

    // New inputs, as at the next commit, list the family again and observe the calibration.
    world
        .git
        .set_object("src", ignite_core::ids::Oid::new("b".repeat(40)).unwrap());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"meter:a\", \"digest\": \"calibration-2\"}\n{\"check\": \"frames:a\"}\n"
            .to_owned();
    let next = round();
    assert_eq!(lists(&world, "meter").len(), 2);
    assert!(world.builds.requests().len() > builds);
    let key = |set: &crate::tip::TipSet| {
        set.checks
            .iter()
            .find(|c| c.family == "meter")
            .unwrap()
            .key
            .clone()
    };
    assert_ne!(key(&next), key(&first));
}

#[test]
fn scheduled_builds_leave_candidates_only_while_enabled_and_named_witnesses_still_run() {
    let mut world = world(
        r#"
[family.ios]
kind="regression"
adapter="jsonl"
platforms=["macos"]
builds=true
native_tier="scheduled"
list="lister ios"
run="runner {checks}"
inputs=["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"ios:a\"}\n{\"check\":\"ios:b\"}\n".into();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let active = world.checks.regression_checks(&world.ctx, &tree()).unwrap();
    assert!(active.checks.is_empty());
    assert!(lists(&world, "ios").is_empty());
    let name = CheckName::new("ios:b").unwrap();
    let required = world
        .checks
        .regression_with_witnesses(
            &world.ctx,
            &tree(),
            ListingPhase::All,
            &[name.clone()].into(),
            &std::collections::BTreeSet::new(),
        )
        .unwrap();
    assert_eq!(required.checks.len(), 1, "{required:?}");
    assert_eq!(required.checks[0].check, name);
    world.ctx.config.gate.zero_extra_builds = false;
    assert_eq!(
        world
            .checks
            .regression_checks(&world.ctx, &tree())
            .unwrap()
            .checks
            .len(),
        2
    );
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = false;
    assert_eq!(
        world
            .checks
            .regression_checks(&world.ctx, &tree())
            .unwrap()
            .checks
            .len(),
        2
    );
}

#[test]
fn native_sweeps_reserve_one_core_but_cannot_certify_a_family_with_a_disabled_check() {
    let mut history = FakeHistory::default();
    let off = CheckName::new("ios:b").unwrap();
    history.replies.insert(
        "ios".into(),
        CheckStatsReply {
            startup_billions: None,
            startup_cpu_s: None,
            family: "ios".into(),
            family_rate: 0.0,
            runs: None,
            checks: vec![CheckStats {
                last_result: None,
                check: off,
                family: "ios".into(),
                state: CheckState::Off,
                areas: Vec::new(),
                median_cost: None,
                unit: "cpu_s".into(),
            }],
        },
    );
    let mut world = world(
        r#"
[family.ios]
kind="regression"
adapter="jsonl"
platforms=["macos"]
native_tier="scheduled"
list="lister ios"
run="runner {checks}"
inputs=["src"]
"#,
        &[],
        history,
    );
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"ios:a\"}\n{\"check\":\"ios:b\"}\n".into();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let report = world
        .checks
        .run_native(&world.ctx, &tree(), "ios", true)
        .unwrap();
    assert_eq!((report.0, report.1), (1, 2), "{report:?}");
    assert!(report.3.is_some());
    let commands = world.launcher.runs.lock().unwrap();
    assert!(commands.iter().any(|spec| spec.args[0] == "runner"));
    for command in commands.iter() {
        assert_eq!(command.cores, 1);
        assert_eq!(
            command.reserve,
            Some(ignite_core::traits::Reserve::TipRound)
        );
        assert!(!command.grows);
        assert!(!command.args.contains(&"ios:b".to_owned()));
    }
}

fn native_fixture() -> (World, rusqlite::Connection) {
    use ignite_core::protocol::hub::MachineRegister;
    use ignite_core::tipround::{native::Schedule, shared::Policy};
    use ignite_store::hub::{candidate_round, fleet, open_in_memory};

    let mut world = world(
        r#"
[product.binary]
build = "builder"
inputs = ["src"]
outputs = ["out"]

[family.ios]
kind="regression"
adapter="jsonl"
platforms=["macos"]
native_tier="scheduled"
builds=true
needs=["binary"]
list="lister ios"
run="runner {checks}"
inputs=["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() = "{\"check\":\"ios:a\"}\n".into();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let ctx = &world.ctx;
    let hub = open_in_memory().unwrap();
    let due = Timestamp::EPOCH;
    fleet::register(
        &hub,
        &MachineRegister {
            machine: ctx.machine.clone(),
            name: "local".into(),
            os: Os::Macos,
            cores: 4,
            memory_mb: 4096,
            families: Vec::new(),
            version: String::new(),
        },
        due,
    )
    .unwrap();
    candidate_round::publish_schedules(
        &hub,
        &Policy::from_config(&ctx.config),
        &[Schedule {
            family: "ios".into(),
            platform: Os::Macos,
            host: Some("local".into()),
            hours: 6,
            cloud: false,
        }],
        due,
    )
    .unwrap();

    (world, hub)
}

/// The last tree is unavailable to ordinary sweeps. A reserved sweep can
/// start there, yield to a landing, then finish at the original master.
#[test]
fn a_reserved_native_sweep_retries_the_pinned_target_after_preemption() {
    use crate::land::env::MachineTrees;
    use crate::main::NativeSweep;
    use crate::steps::{Kind, Work};
    use ignite_core::ids::Handle;
    use ignite_core::tipround::native::{RESERVE_AFTER_S, Request};
    use ignite_core::traits::Reserve;
    use ignite_store::hub::tip_coverage::native;
    use std::time::Duration;

    let (world, mut hub) = native_fixture();
    let ctx = &world.ctx;
    let due = Timestamp::EPOCH;
    let f = crate::trees::tests::Fixture::new(0, 1);
    let mut source = FakeTrees::new(&world.dir, &[]);
    source.head = f.tip();
    let sweep = NativeSweep {
        checks: daemon(
            &world,
            ignite_store::local::open_in_memory().unwrap(),
            source,
        ),
        trees: Arc::new(MachineTrees {
            trees: f.trees.clone(),
        }),
    };
    let claim = Request::Claim { master: f.tip() };
    let early = native::apply(&mut hub, &ctx.machine, &claim, due).unwrap();
    assert!(!early.reserve);
    let report = sweep
        .report(ctx, &early.job.unwrap(), early.reserve)
        .unwrap();
    assert!(world.launcher.runs.lock().unwrap().is_empty());
    native::apply(&mut hub, &ctx.machine, &report, due).unwrap();

    let now = due.plus_seconds(RESERVE_AFTER_S);
    let next = Request::Claim {
        master: Commit::new("abcdef0").unwrap(),
    };
    let late = native::apply(&mut hub, &ctx.machine, &next, now).unwrap();
    assert!(late.reserve);
    let job = late.job.unwrap();
    let activity = |id: &str| {
        f.record_handle(id, "running");
        let work =
            crate::steps::global().begin(Kind::Verb(NativeSweep::NAME.into()), Work::default());
        work.attach_handle(&Handle::new(id).unwrap());
        work
    };
    let first = activity("N-8");
    let running = first.clone();
    let (send, started) = std::sync::mpsc::channel();
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        send.send(()).unwrap();
        assert!(running.wait_stop_requested(Duration::from_secs(60)));
    }));
    let (landing, report) = std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let _entered = first.enter();
            let result = sweep.report(ctx, &job, late.reserve);
            first.finish();
            result.unwrap()
        });
        started.recv_timeout(Duration::from_secs(60)).unwrap();
        let landing = f.trees.lease_landing("land", &f.tip()).unwrap().unwrap();
        (landing, worker.join().unwrap())
    });
    assert!(first.stop_requested());
    assert_eq!(lists(&world, "ios").len(), 1);
    let builds = world.builds.requests_for();
    assert!(!builds.is_empty());
    for (_, who) in builds {
        assert_eq!(who.class, Class::Idle);
        assert_eq!(who.reserve, Some(Reserve::TipRound));
    }
    for command in world.launcher.runs.lock().unwrap().iter() {
        assert_eq!(command.tree.as_ref(), Some(&landing.tree));
        assert_eq!(command.class, Class::Tip);
        assert_eq!(command.reserve, Some(Reserve::TipRound));
        assert_eq!(command.cores, 1);
        assert!(!command.grows);
    }
    native::apply(&mut hub, &ctx.machine, &report, now).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    assert_eq!(row.due, due);
    assert_eq!(row.target, Some(f.tip()));
    assert_eq!(row.verified, None);
    assert!(row.failure.is_some());

    f.trees.release_landing(&landing.tree, None).unwrap();
    *world.launcher.on_run.lock().unwrap() = None;
    let retry = native::apply(&mut hub, &ctx.machine, &next, row.next_try).unwrap();
    let second = activity("N-9");
    let _entered = second.enter();
    let complete = sweep
        .report(ctx, &retry.job.unwrap(), retry.reserve)
        .unwrap();
    native::apply(&mut hub, &ctx.machine, &complete, row.next_try).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    assert_eq!(row.verified, Some(f.tip()));
    assert_eq!((row.passed, row.total), (1, 1));
    assert_eq!(row.target, None);
}
