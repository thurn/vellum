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
    let state = |check, state| CheckStats {
        last_result: None,
        check,
        family: "ios".into(),
        state,
        areas: Vec::new(),
        median_cost: None,
        unit: "cpu_s".into(),
    };
    history.replies.insert(
        "ios".into(),
        CheckStatsReply {
            startup_billions: None,
            startup_cpu_s: None,
            family: "ios".into(),
            family_rate: 0.0,
            runs: None,
            checks: vec![
                state(name("ios:b"), CheckState::Off),
                state(name("ios:c"), CheckState::Uncached),
            ],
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
        "{\"check\":\"ios:a\"}\n{\"check\":\"ios:b\"}\n{\"check\":\"ios:c\"}\n".into();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let report = world
        .checks
        .run_native(&world.ctx, &tree(), "ios", true)
        .unwrap();
    assert_eq!((report.0, report.1), (2, 3), "{report:?}");
    assert!(report.3.is_some());
    let retry = world
        .checks
        .run_native(&world.ctx, &tree(), "ios", true)
        .unwrap();
    assert_eq!(retry, report);
    assert_eq!(world.launcher.commands("runner")[1], ["runner", "ios:c"]);
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    world
        .checks
        .run_native(&world.ctx, &tree(), "ios", true)
        .unwrap();
    assert_eq!(
        world.launcher.commands("runner")[2],
        ["runner", "ios:a", "ios:c"]
    );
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

fn register_sweep_host(hub: &rusqlite::Connection, id: &MachineId, os: Os, host: &str) {
    ignite_store::hub::fleet::register(
        hub,
        &ignite_core::protocol::hub::MachineRegister {
            machine: id.clone(),
            name: host.to_owned(),
            os,
            cores: 4,
            memory_mb: 4096,
            families: Vec::new(),
            version: String::new(),
        },
        Timestamp::EPOCH,
    )
    .unwrap();
}

/// The Linux client matrix ran for hours as one run, which stored no result until every check
/// had run. Each daemon restart ended it partway and the next attempt began again, so it never
/// finished. A sweep stores each batch's results before the next batch starts.
#[test]
fn a_native_sweep_stores_each_batch_before_running_the_next() {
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
        FakeHistory::default(),
    );
    let batch = crate::checks::split::NATIVE_BATCH;
    let mut inventory = String::new();
    for i in 0..=batch {
        writeln!(inventory, "{{\"check\":\"ios:{i:04}\"}}").unwrap();
    }
    *world.launcher.listing.lock().unwrap() = inventory;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let seen = Arc::new(Mutex::new(Vec::<Vec<String>>::new()));
    *world.launcher.on_run.lock().unwrap() = Some(Box::new({
        let (hub, seen) = (world.hub.clone(), seen.clone());
        move || {
            let stored = hub
                .stored_results()
                .iter()
                .map(|r| r.key.check.to_string())
                .collect();
            seen.lock().unwrap().push(stored);
        }
    }));
    let report = world
        .checks
        .run_native(&world.ctx, &tree(), "ios", true)
        .unwrap();
    assert_eq!(
        (report.0, report.1),
        (batch as u32 + 1, batch as u32 + 1),
        "{report:?}"
    );
    let seen: Vec<usize> = seen.lock().unwrap().iter().map(Vec::len).collect();
    assert_eq!(seen, [0, batch]);
}

/// The `client-corpus` sweep's 44 checks, about 5 minutes each, ran as one command for four
/// hours until its host went offline, and stored nothing. An exploration's checks are that
/// coarse, so its sweep stores each check's result before the next one runs.
#[test]
fn an_exploration_sweep_stores_each_check_before_running_the_next() {
    let mut world = world(
        r#"
[family.corpus]
kind="exploration"
adapter="jsonl"
platforms="any"
native_tier="scheduled"
stage="nightly"
schedule_hours=24
list="lister corpus"
next="nexter corpus"
run="runner {checks}"
inputs=["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"corpus:a\"}\n{\"check\":\"corpus:b\"}\n{\"check\":\"corpus:c\"}\n".into();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.family_shares = true;
    let seen = Arc::new(Mutex::new(Vec::<usize>::new()));
    *world.launcher.on_run.lock().unwrap() = Some(Box::new({
        let (hub, seen) = (world.hub.clone(), seen.clone());
        move || seen.lock().unwrap().push(hub.stored_results().len())
    }));
    let report = world
        .checks
        .run_native(&world.ctx, &tree(), "corpus", true)
        .unwrap();
    assert_eq!((report.0, report.1), (3, 3), "{report:?}");
    assert_eq!(*seen.lock().unwrap(), [0, 1, 2]);
}

pub(super) fn native_fixture() -> (World, rusqlite::Connection) {
    use ignite_core::tipround::{native::Schedule, shared::Policy};
    use ignite_store::hub::{candidate_round, open_in_memory};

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
    register_sweep_host(&hub, &ctx.machine, Os::Macos, "local");
    candidate_round::publish_schedules(
        &hub,
        &Policy::from_config(&ctx.config),
        &[Schedule {
            family: "ios".into(),
            platform: Os::Macos,
            host: Some("local".into()),
            hours: 6,
            cloud: false,
            reserved: false,
            cpu_minutes: None,
        }],
        due,
    )
    .unwrap();

    (world, hub)
}

fn claim_at(master: Commit) -> ignite_core::tipround::native::Request {
    ignite_core::tipround::native::Request::Claim {
        master,
        yielding: None,
    }
}

/// The last tree is unavailable to ordinary sweeps. A reserved sweep can
/// start there, yield to a landing, then finish at the original master.
#[test]
fn a_reserved_native_sweep_retries_the_pinned_target_after_preemption() {
    use crate::land::env::MachineTrees;
    use crate::main::NativeSweep;
    use crate::steps::{Kind, Work};
    use ignite_core::ids::Handle;
    use ignite_core::tipround::native::RESERVE_AFTER_S;
    use ignite_store::hub::tip_coverage::native;

    let (world, mut hub) = native_fixture();
    let ctx = &world.ctx;
    let due = Timestamp::EPOCH;
    let f = crate::trees::tests::Fixture::new(0, 1);
    let batch = crate::checks::split::NATIVE_BATCH;
    let count = 3 * batch;
    let mut inventory = String::new();
    for i in 0..count {
        writeln!(inventory, "{{\"check\":\"ios:{i:04}\"}}").unwrap();
    }
    *world.launcher.listing.lock().unwrap() = inventory;
    let restart = || {
        let mut source = FakeTrees::new(&world.dir, &[]);
        source.head = f.tip();
        let checks = daemon(
            &world,
            ignite_store::local::open(&world.dir.join("native.db")).unwrap(),
            source,
        );
        let trees = Arc::new(MachineTrees {
            trees: f.trees.clone(),
        });
        NativeSweep::new(checks, trees)
    };
    let sweep = restart();
    let claim = claim_at(f.tip());
    let early = native::apply(&mut hub, &ctx.machine, &claim, due).unwrap();
    assert!(!early.reserve);
    let report = sweep
        .report(ctx, &early.job.unwrap(), early.reserve)
        .unwrap();
    assert!(world.launcher.runs.lock().unwrap().is_empty());
    native::apply(&mut hub, &ctx.machine, &report, due).unwrap();

    let mut now = due.plus_seconds(RESERVE_AFTER_S);
    let next = claim_at(Commit::new("abcdef0").unwrap());
    drop(sweep);

    let activity = |id: &str| {
        f.record_handle(id, "running");
        let work =
            crate::steps::global().begin(Kind::Verb(NativeSweep::NAME.into()), Work::default());
        work.attach_handle(&Handle::new(id).unwrap());
        work
    };
    for (i, id) in ["N-8", "N-9"].into_iter().enumerate() {
        let sweep = restart();
        let late = native::apply(&mut hub, &ctx.machine, &next, now).unwrap();
        assert!(late.reserve);
        let (landing, report) = preempt_after_batch(&world, &f, &sweep, late, &activity(id));
        native::apply(&mut hub, &ctx.machine, &report, now).unwrap();
        let row = native::active(&hub).unwrap().pop().unwrap();
        assert_eq!(row.due, due);
        assert_eq!(row.target, Some(f.tip()));
        assert_eq!(row.verified, None);
        assert!(row.failure.is_some());

        let saved = batch * (i + 1);
        assert_eq!(world.hub.stored_results().len(), saved);
        assert_eq!((row.passed as usize, row.total as usize), (saved, count));
        now = row.next_try;
        // A turn while the landing still holds the only tree cannot
        // refresh or erase the measurement.
        let busy = native::apply(&mut hub, &ctx.machine, &next, now).unwrap();
        let empty = sweep.report(ctx, &busy.job.unwrap(), busy.reserve).unwrap();
        native::apply(&mut hub, &ctx.machine, &empty, now).unwrap();
        let pending = native::active(&hub).unwrap().pop().unwrap();
        assert_eq!(pending.measured, row.measured);
        assert_eq!((pending.passed, pending.total), (row.passed, row.total));
        assert_eq!(pending.verified, None);
        now = pending.next_try;
        f.trees.release_landing(&landing.tree, None).unwrap();
    }
    let sweep = restart();
    let retry = native::apply(&mut hub, &ctx.machine, &next, now).unwrap();
    let last = activity("N-10");
    let _entered = last.enter();
    let complete = sweep
        .report(ctx, &retry.job.unwrap(), retry.reserve)
        .unwrap();
    native::apply(&mut hub, &ctx.machine, &complete, now).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    assert_eq!(row.verified, Some(f.tip()));
    assert_eq!((row.passed as usize, row.total as usize), (count, count));
    assert_eq!(world.hub.stored_results().len(), count);
    let commands = world.launcher.commands("runner");
    assert_eq!(commands.len(), 5);
    assert_eq!(commands[1], commands[2]);
    assert_eq!(commands[3], commands[4]);
    assert_eq!(row.target, None);
}

fn preempt_after_batch(
    world: &World,
    f: &crate::trees::tests::Fixture,
    sweep: &crate::main::NativeSweep,
    late: ignite_core::tipround::native::Reply,
    work: &Arc<crate::steps::Activity>,
) -> (
    crate::trees::TreeLease,
    ignite_core::tipround::native::Request,
) {
    use ignite_core::traits::Reserve;
    use std::time::Duration;
    let job = late.job.unwrap();

    let running = work.clone();
    let (send, started) = std::sync::mpsc::channel();
    let commands = AtomicU64::new(0);
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        if commands.fetch_add(1, Ordering::Relaxed) == 1 {
            send.send(()).unwrap();
            assert!(running.wait_stop_requested(Duration::from_secs(60)));
        }
    }));
    let (landing, report) = std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let _entered = work.enter();
            let result = sweep.report(&world.ctx, &job, late.reserve);
            work.finish();
            result.unwrap()
        });
        started.recv_timeout(Duration::from_secs(60)).unwrap();
        let landing = f.trees.lease_landing("land", &f.tip()).unwrap().unwrap();
        (landing, worker.join().unwrap())
    });
    assert!(work.stop_requested());
    *world.launcher.on_run.lock().unwrap() = None;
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
    (landing, report)
}

/// Use the repository's actual policy, products and families. The fake tree
/// has one input directory and the scripted launcher supplies JSONL results.
fn nightly_explorations() -> World {
    use ignite_core::test_files::{read_dir, read_to_string};
    let mut w = world("", &[], FakeHistory::default());
    let config = Config::parse("ignite.toml", &read_to_string("ignite.toml").unwrap()).unwrap();
    let dir = &config.repository.checks;
    let files = read_dir(dir)
        .unwrap()
        .map(|entry| dir.join(entry.unwrap().file_name()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .map(|path| {
            let text = read_to_string(&path).unwrap();
            (path, text)
        })
        .collect::<Vec<_>>();
    let mut manifest = Manifest::from_files(&files).unwrap();
    let errors = manifest.share_errors(&config);
    assert!(errors.is_empty(), "{errors:?}");
    manifest
        .families
        .retain(|_, d| d.family.kind == ignite_core::manifest::Kind::Exploration);
    for (name, d) in &mut manifest.families {
        d.family.inputs = vec!["src".to_owned().into()];
        d.family.list = Some(format!("lister {name}"));
        d.family.run = Some("runner {checks}".into());
    }
    for product in manifest.products.values_mut() {
        product.inputs = vec!["src".to_owned().into()];
    }
    let settings = &mut Arc::get_mut(&mut w.checks).unwrap().settings;
    settings.hostname = config.candidate_hosts()[&settings.os].clone();
    settings.manifest = manifest;
    w.ctx.config = config;
    w
}

#[test]
fn a_busy_day_sweeps_the_four_local_inventories_without_idle_or_cloud_work() {
    use ignite_core::tipround::{native, shared::Policy};
    use ignite_store::hub::{candidate_round, open_in_memory, tip_coverage};

    let mut w = nightly_explorations();
    let config = &mut w.ctx.config;
    config.audits.nightly_cloud_cpu_hours = 0.;
    // The fake machines run native schedules without advertising train support.
    config.train.enabled = false;
    let mut nightly = w.checks.settings.manifest.clone();
    nightly.select_stage(config, RunStage::TipAfter);
    let jobs = native::schedules(config, &nightly);
    let expected = [
        "client-corpus",
        "client-frame-trend",
        "client-gate",
        "client-interface-frame-limits",
    ];
    assert_eq!(
        jobs.iter().map(|j| j.family.as_str()).collect::<Vec<_>>(),
        expected
    );
    let idle = w.checks.exploration_families();
    for job in &jobs {
        assert!(!job.cloud && job.hours == 24);
        assert!(idle.contains(&job.family));
        assert!(nightly.families[&job.family].family.next.is_some());
    }
    for family in config.audits.families() {
        assert!(idle.contains(family));
        assert!(!jobs.iter().any(|j| j.family == *family));
    }
    let mut hub = open_in_memory().unwrap();
    let due = Timestamp::EPOCH;
    let hosts = config.candidate_hosts();
    for (&os, host) in &hosts {
        register_sweep_host(&hub, &MachineId::new(host).unwrap(), os, host);
    }
    candidate_round::publish_schedules(&hub, &Policy::from_config(config), &jobs, due).unwrap();
    let first: BTreeMap<_, _> = tip_coverage::native::active(&hub)
        .unwrap()
        .into_iter()
        .map(|row| (row.schedule.family, row.due))
        .collect();
    // No idle worker ran. Give every host time to claim its reserve.
    let now = first
        .values()
        .max()
        .unwrap()
        .plus_seconds(native::RESERVE_AFTER_S);
    let master = Commit::new("abc1234").unwrap();
    let claim = claim_at(master.clone());
    *w.launcher.listing.lock().unwrap() = r#"{"check":"client-corpus:first"}
{"check":"client-corpus:last"}
{"check":"client-interface-frame-limits:matrix"}
{"check":"client-gate:board"}"#
        .into();
    // Portable sweeps can go to a different host. Each host spreads its own
    // daily jobs evenly and must be able to claim and finish all of them.
    for (os, host) in hosts {
        w.ctx.machine = MachineId::new(&host).unwrap();
        let mut checks = daemon(
            &w,
            ignite_store::local::open_in_memory().unwrap(),
            FakeTrees::new(&w.dir, &[]),
        );
        let settings = &mut Arc::get_mut(&mut checks).unwrap().settings;
        settings.os = os;
        settings.hostname = host;
        let owned: Vec<_> = jobs.iter().filter(|j| j.platform == os).collect();
        for (i, expected) in owned.iter().enumerate() {
            assert_eq!(
                first[&expected.family],
                due.plus_seconds(86_400. * i as f64 / owned.len() as f64)
            );
            let reply = tip_coverage::native::apply(&mut hub, &w.ctx.machine, &claim, now).unwrap();
            assert!(reply.reserve);
            let job = reply.job.unwrap();
            assert!(!job.rotation && job.selected.is_empty());
            let report = checks
                .native_report(&w.ctx, &tree(), &job, reply.reserve)
                .unwrap();
            tip_coverage::native::apply(&mut hub, &w.ctx.machine, &report, now).unwrap();
        }
    }
    for row in tip_coverage::native::active(&hub).unwrap() {
        assert_eq!(row.verified.as_ref(), Some(&master), "{row:?}");
        assert_eq!(row.passed_at, Some(now));
        // The next deadline is within a day and keeps the sweep's time of day.
        let next = row.due.seconds_since(first[&row.schedule.family]) % 86_400.0;
        assert!(next == 0.0 && row.due > now && row.due <= now.plus_seconds(86_400.));
    }
    let stored = w.hub.stored_results();
    assert_eq!(stored.len(), 5, "{stored:?}");
    assert!(
        stored
            .iter()
            .any(|r| r.key.check == name("client-frame-trend:abc1234"))
    );
    assert!(stored.iter().all(|r| r.stage == Some(RunStage::TipAfter)));
    assert!(w.launcher.runs.lock().unwrap().iter().all(|s| s.cores == 1
        && !s.grows
        && s.reserve == Some(ignite_core::traits::Reserve::TipRound)));
    assert!(w.hub.audit_work_requests().is_empty());
}

#[test]
fn a_scheduled_exploration_requires_a_full_listing_and_reports_confirmed_failures() {
    use ignite_core::tipround::native::{Coverage, Request as Sweep, schedules};
    let w = nightly_explorations();
    let family = "client-corpus";
    let job = schedules(&w.ctx.config, &w.checks.settings.manifest)
        .into_iter()
        .find(|j| j.family == family)
        .unwrap();
    let mut job = Coverage::new(job, Timestamp::EPOCH);
    job.target = Some(Commit::new("abc1234").unwrap());
    let report = || w.checks.native_report(&w.ctx, &tree(), &job, true).unwrap();
    assert!(matches!(
        report(),
        Sweep::Report {
            total: 0,
            incomplete: Some(_),
            ..
        }
    ));
    *w.launcher.listing.lock().unwrap() = r#"{"check":"client-corpus:first"}
{"check":"client-corpus:last"}"#
        .into();
    w.launcher.script("client-corpus:last", &[None, None, None]);
    let missing = report();
    assert!(
        matches!(
            missing,
            Sweep::Report {
                passed: 1,
                total: 2,
                failed: None,
                incomplete: Some(_),
                ..
            }
        ),
        "{missing:?}"
    );
    assert!(w.hub.exploration_finds().is_empty());
    w.launcher
        .script("client-corpus:last", &[Some("fail"), Some("fail")]);
    let failed = report();
    assert!(
        matches!(&failed, Sweep::Report { passed: 1, total: 2, failed: Some(check), failures, .. } if failures.is_empty() && *check == name("client-corpus:last")),
        "{failed:?}"
    );
    let finds = w.hub.exploration_finds();
    assert_eq!(finds.len(), 1);
    assert_eq!(finds[0].check, name("client-corpus:last"));
    assert_eq!(Some(&finds[0].commit), job.target.as_ref());
    assert_eq!(finds[0].replay, "runner client-corpus:last");
    assert!(finds[0].output.contains("src/a.py:3"));
}

#[test]
fn a_commit_sample_needs_a_capable_host_and_an_actual_verdict() {
    use ignite_core::tipround::native::{Coverage, Request as Sweep, schedules};
    let mut w = nightly_explorations();
    let family = "client-frame-trend";
    let manifest = &w.checks.settings.manifest;
    let trend = |cfg: &Config| {
        schedules(cfg, manifest)
            .into_iter()
            .find(|j| j.family == family)
    };
    let mut job = Coverage::new(trend(&w.ctx.config).unwrap(), Timestamp::EPOCH);
    job.target = Some(Commit::new("abc1234").unwrap());
    w.launcher
        .script("client-frame-trend:abc1234", &[Some("cannot-run")]);
    let report = w
        .checks
        .native_report(&w.ctx, &tree(), &job, false)
        .unwrap();
    assert!(
        matches!(
            report,
            Sweep::Report {
                passed: 0,
                total: 1,
                incomplete: Some(_),
                ..
            }
        ),
        "{report:?}"
    );
    assert!(w.hub.exploration_finds().is_empty());
    for _ in 0..2 {
        let pass = w
            .checks
            .native_report(&w.ctx, &tree(), &job, false)
            .unwrap();
        assert!(matches!(
            pass,
            Sweep::Report {
                passed: 1,
                incomplete: None,
                ..
            }
        ));
    }
    assert_eq!(w.launcher.commands("runner").len(), 3);
    let cfg = &mut w.ctx.config;
    let host = job.schedule.host.unwrap();
    cfg.machine.get_mut(&host).unwrap().families = Some(Vec::new());
    let alternate = trend(cfg).unwrap();
    assert_eq!(alternate.platform, Os::Linux);
    assert_eq!(
        alternate.host.as_ref(),
        cfg.candidate_hosts().get(&Os::Linux)
    );
    cfg.gate.family_shares = false;
    assert!(trend(cfg).is_none());
}

#[test]
fn native_regressions_report_each_key_and_diagnostic_only_for_the_assigned_commit() {
    use ignite_core::tipround::native::Request;
    use ignite_store::hub::tip_coverage::native;
    let (w, mut hub) = native_fixture();
    let start = Timestamp::EPOCH;
    let claim = claim_at("abc1234".parse().unwrap());
    let job = native::apply(&mut hub, &w.ctx.machine, &claim, start)
        .unwrap()
        .job
        .unwrap();
    let report = |job| w.checks.native_report(&w.ctx, &tree(), job, false).unwrap();
    *w.launcher.listing.lock().unwrap() = r#"{"check":"ios:a"}
{"check":"ios:b"}
{"check":"ios:c"}"#
        .into();
    w.launcher.script("ios:a", &[None, None, None]);
    w.launcher.script("ios:b", &[Some("cannot-run")]);
    w.launcher.script("ios:c", &[Some("fail"), Some("pass")]);
    let interrupted = report(&job);
    assert!(
        matches!(&interrupted, Request::Report {
        failed: None, failures, incomplete: Some(_), ..
    } if failures.is_empty()),
        "{interrupted:?}"
    );
    native::apply(&mut hub, &w.ctx.machine, &interrupted, start).unwrap();
    assert!(native::repairs(&hub).unwrap().is_empty());

    let retry = start.plus_seconds(300.);
    let job = native::apply(&mut hub, &w.ctx.machine, &claim, retry)
        .unwrap()
        .job
        .unwrap();
    let mut wrong = job.clone();
    wrong.target = Some("bbbb".parse().unwrap());
    assert!(
        matches!(report(&wrong), Request::Report { failed: None, failures, .. } if failures.is_empty())
    );
    for check in ["ios:a", "ios:b"] {
        w.launcher.script(check, &[Some("fail"), Some("fail")]);
    }
    let failed = report(&job);
    native::apply(&mut hub, &w.ctx.machine, &failed, retry).unwrap();
    let repairs = native::repairs(&hub).unwrap();
    assert_eq!(repairs.len(), 2, "{failed:?}");
    for check in ["ios:a", "ios:b"] {
        let row = repairs
            .iter()
            .find(|r| r.failure.key.check == name(check))
            .unwrap();
        assert_eq!(Some(&row.target), job.target.as_ref());
        assert_eq!(row.platform, Os::Macos);
        assert!(row.failure.output.contains("src/a.py:3"));
    }
    assert!(w.hub.exploration_finds().is_empty());
}
