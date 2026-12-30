//! Cloud builds can need disk space while another command is using the checkout.

use ignite_core::protocol::hub::RunStage;
use std::fs::File;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use ignite_core::protocol::hub::DiskObservation;

use super::*;
use crate::build::{BuildManager, BuildSettings, DiskRoom, TreeFacts};
use crate::steps::{Kind, Steps, Work};
use crate::trees::RoomReclaim;
use crate::trees::tests::{count_size_scans, count_target_walks};

const GB: u64 = ignite_core::capacity::BYTES_PER_GB;
const FREE: u64 = 1_800_000_000;
const MEASURED: u64 = 4_700_000_000;

const MIXED_GATE: &str = r#"
[product.rust-tests]
build = "make tests"
compiles = true
inputs = ["src"]
outputs = ["target"]

[family.rust]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
list_needs = []
needs = ["rust-tests"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]

[family.lint]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
builds = true
list = "lister"
run = "runner {checks}"
inputs = ["src"]

"#;

impl TreeFacts for FakeTrees {
    fn path(&self, tree: &TreeId) -> Option<PathBuf> {
        TreeSource::path(self, tree)
    }

    fn tracked(&self, path: &Path) -> Result<Vec<String>> {
        TreeSource::tracked(self, path)
    }

    fn crate_graph(
        &self,
        path: &Path,
        tracked: &[String],
        scope: &crate::build::CargoScope,
    ) -> Result<CrateGraph> {
        TreeSource::crate_graph(self, path, tracked, scope)
    }
}

struct ScratchRoom {
    lint_cache: PathBuf,
    /// Free while the lint cache is still present.
    before_reclaim: u64,
    /// Free once the lint cache is gone, which a test moves as other files come and go.
    remaining: AtomicU64,
    reader: Mutex<Option<Box<dyn Send>>>,
    /// How long the builds wait before the reader ends, if it does.
    reader_ends_after: Option<Duration>,
    paused: Mutex<Duration>,
    /// The longest that the builds may wait.
    longest: Duration,
    /// Each reading takes a second, and pauses advance by their requested duration.
    clock: Arc<FakeClock>,
}

impl DiskRoom for ScratchRoom {
    fn available(&self, _: &Path) -> Option<u64> {
        self.clock.advance(1.0);
        Some(if self.lint_cache.exists() {
            self.before_reclaim
        } else {
            self.remaining.load(Ordering::Relaxed)
        })
    }

    fn pause(&self, how_long: Duration) {
        let mut paused = self.paused.lock().unwrap();
        *paused += how_long;
        assert!(
            *paused <= self.longest,
            "the build kept waiting after its reader should have ended"
        );
        self.clock.advance(how_long.as_secs_f64());
        if self.reader_ends_after.is_some_and(|after| *paused >= after)
            && let Some(reader) = self.reader.lock().unwrap().take()
        {
            assert!(self.lint_cache.is_file());
            drop(reader);
        }
    }
}

struct RebasingGate {
    world: World,
    build_tree: crate::trees::tests::Fixture,
    tree: TreeId,
    room: Arc<ScratchRoom>,
}

impl RebasingGate {
    fn new(remaining: u64, held: bool, finish_reader_on_wait: bool) -> Self {
        let ends = finish_reader_on_wait.then_some(Duration::ZERO);
        Self::with_headroom(remaining, held, ends, 0)
    }

    fn with_headroom(
        remaining: u64,
        held: bool,
        reader_ends_after: Option<Duration>,
        headroom: u64,
    ) -> Self {
        let world = world(MIXED_GATE, &["src/a.py"], FakeHistory::default());
        *world.launcher.listing.lock().unwrap() =
            "{\"check\":\"lint:all\"}\n{\"check\":\"rust:tests\"}\n".to_owned();
        let build_tree = crate::trees::tests::Fixture::checkout_only_with_headroom(1, headroom);
        let tree = build_tree.lease("T.1", false).tree;
        build_tree
            .trees
            .config()
            .compiled_outputs
            .set(["target".to_owned(), "target/clippy".to_owned()].into());
        let lint_cache = build_tree.repo.join("target/clippy/debug/warm.rmeta");
        fs::create_dir_all(lint_cache.parent().unwrap()).unwrap();
        fs::write(&lint_cache, [1; 3072]).unwrap();
        let built = build_tree.repo.join("target/debug/kept-test");
        fs::create_dir_all(built.parent().unwrap()).unwrap();
        fs::write(built, "seeded tests").unwrap();
        let reader = held.then(|| {
            let lock = crate::trees::command_lock(&build_tree.repo).unwrap();
            lock.lock_shared().unwrap();
            Box::new(lock) as Box<dyn Send>
        });
        let room = Arc::new(ScratchRoom {
            lint_cache,
            before_reclaim: FREE,
            remaining: remaining.into(),
            reader: Mutex::new(reader),
            reader_ends_after,
            paused: Mutex::default(),
            longest: reader_ends_after
                .unwrap_or_default()
                .max(Duration::from_secs(30 + 240)),
            clock: build_tree.clock.clone(),
        });
        Self {
            world,
            build_tree,
            tree,
            room,
        }
    }

    fn run_checks<T>(
        &self,
        options: &RunOptions,
        run: impl FnOnce(&Checks, &Context, &RunOptions) -> T,
    ) -> T {
        self.run_checks_with_builds(options, |_| {}, run)
    }

    fn run_checks_with_builds<T>(
        &self,
        options: &RunOptions,
        setup_builds: impl FnOnce(&BuildManager),
        run: impl FnOnce(&Checks, &Context, &RunOptions) -> T,
    ) -> T {
        let world = &self.world;
        let path = &self.build_tree.repo;
        let builds = BuildManager::new(
            BuildSettings {
                manifest: world.checks.settings.manifest.clone().into(),
                checks: world.ctx.config.repository.checks.clone(),
                records: world.dir.join("build-records"),
                cores: 1,
                class: options.class,
                ignite: world.checks.settings.ignite_exe.clone(),
                shims: world.checks.settings.shims.clone(),
            },
            world.launcher.clone(),
            world.git.clone(),
            Arc::new(FakeTrees::new(path, &["src/a.py"])),
        )
        .with_room(self.room.clone())
        .with_room_outputs(BTreeMap::from([(
            "rust-tests".to_owned(),
            vec!["target".to_owned(), "target/clippy".to_owned()],
        )]));
        builds.attach_trees(&self.build_tree.trees);
        builds.seed_growth("rust-tests", &[MEASURED, MEASURED]);
        setup_builds(&builds);
        let ctx = Context {
            builds: Arc::new(builds),
            ..world.ctx.clone()
        };
        let checks = daemon(
            world,
            ignite_store::local::open_in_memory().unwrap(),
            FakeTrees::new(path, &["src/a.py"]),
        );
        let steps = Steps::new(self.room.clock.clone());
        steps.measure_disk(|| Some(FREE));
        let activity = steps.begin(Kind::Verb(options.verb.clone()), Work::default());
        let _entered = activity.enter();
        let result = run(&checks, &ctx, options);
        checks
            .cache
            .record_waits_and_disk(&activity.test_snapshot(), "version");
        result
    }

    fn run(&self) -> GateRun {
        let options = RunOptions {
            verb: "land".to_owned(),
            class: Class::Land,
            stage: RunStage::Gate,
            ..options(false)
        };
        let gate = self.run_checks(&options, |checks, ctx, options| {
            checks.gate_carrying(
                ctx,
                &self.tree,
                options,
                Some(&super::super::Carried {
                    families: vec!["lint".to_owned(), "rust".to_owned()],
                    moved: vec!["src/a.py".to_owned()],
                    rejudged: None,
                    repatched: None,
                }),
                &super::super::Excused::new(),
            )
        });
        assert_eq!(gate.scoped, ["lint", "rust"]);
        assert_eq!(outcome(&gate.run, "lint:all"), Outcome::Pass);
        assert_eq!(
            fs::read_to_string(self.build_tree.repo.join("target/debug/kept-test")).unwrap(),
            "seeded tests",
        );
        gate
    }

    /// The verb's recorded waits: cause, all its seconds and the last reasons.
    fn waits(&self) -> BTreeMap<String, (f64, String)> {
        let mut waits = BTreeMap::<_, (f64, String)>::new();
        for record in self.world.hub.stored_records() {
            if record.verb == "wait" {
                let (seconds, why) = waits.entry(record.family.unwrap()).or_default();
                *seconds += record.wall_s;
                *why = record.waiting_for.unwrap_or_default();
            }
        }
        waits
    }

    fn refusal(&self) -> DiskObservation {
        self.world
            .hub
            .stored_records()
            .into_iter()
            .rev()
            .find_map(|record| {
                (record.verb == "disk-refusal" && record.family.as_deref() == Some("land"))
                    .then_some(record.disk)
                    .flatten()
            })
            .expect("the gate recorded its final admission")
    }
}

#[test]
fn a_cloud_test_reports_a_busy_checkout_after_a_bounded_cleanup_wait() {
    let f = RebasingGate::with_headroom(6 * GB, true, None, 10 * GB);
    let _outputs = crate::build::hold_outputs(
        &f.build_tree.repo,
        &["target/clippy".to_owned()],
        &crate::build::Use::Read,
    )
    .unwrap();
    let run = f.run_checks(&options(false), |checks, ctx, options| {
        checks.run(ctx, &f.tree, &[name("rust:tests")], options)
    });

    assert_eq!(outcome(&run, "rust:tests"), Outcome::Incomplete);
    let output = fs::read_to_string(&run.build_failures[0].1).unwrap();
    assert!(
        output.contains("waited 30 seconds for the shared tree command lock")
            && output.contains("waited 240 seconds for the shared tree command lock"),
        "{output}"
    );
    let waits = f.waits();
    assert!(
        (waits["test:tree-cleanup"].0 - 270.0).abs() < 0.01,
        "{waits:?}"
    );
    assert!(f.room.reader.lock().unwrap().is_some());
    assert!(f.room.lint_cache.is_file());
    assert!(f.world.launcher.commands("make").is_empty());
}

/// The check that needs the build passes, and the builds before and after the wait are one.
#[test]
fn a_gate_waits_for_a_reader_that_outlasts_the_first_cleanup_wait() {
    let ends = Some(Duration::from_secs(90));
    let f = RebasingGate::with_headroom(4_800_000_000, true, ends, 0);
    let gate = f.run();
    assert!(gate.run.passed(), "{gate:?}");
    assert!(gate.run.build_failures.is_empty());
    assert_eq!(f.world.launcher.commands("make").len(), 1);
    assert!(!f.room.lint_cache.exists());
    // The build that was tried again is no refusal.
    let records = f.world.hub.stored_records();
    assert!(records.iter().all(|record| record.verb != "disk-refusal"));
    let waits = f.waits();
    assert!(waits["land:tree-cleanup"].0 >= 90.0, "{waits:?}");
}

/// One gate used to report the build as not started when the landing's Clippy check used the
/// checkout for more than 270 seconds, and the landing ran every check again.
#[test]
fn a_gate_waits_for_its_own_compiling_check_and_then_builds_in_the_same_attempt() {
    let ends = Some(Duration::from_mins(15));
    let f = RebasingGate::with_headroom(4_800_000_000, false, ends, 0);
    let steps = Steps::new(f.room.clock.clone());
    let work = Work {
        session: Some(ignite_core::ids::SessionId::new("s-1").unwrap()),
        ..Work::default()
    };
    let land = steps.begin(Kind::Verb("land".to_owned()), work);
    land.attach_handle(&ignite_core::ids::Handle::new("L-2").unwrap());
    let clippy = crate::checks::RunningAdapter::start(
        &f.build_tree.repo,
        "clippy",
        "target/clippy",
        land.clone(),
    );
    *f.room.reader.lock().unwrap() = Some(Box::new(clippy));

    let gate = f.run();

    assert!(gate.run.passed(), "{gate:?}");
    assert_eq!(outcome(&gate.run, "rust:tests"), Outcome::Pass);
    assert!(gate.run.build_failures.is_empty());
    assert_eq!(f.world.launcher.commands("make").len(), 1);
    let waits = f.waits();
    assert!(waits["land:tree-cleanup"].0 >= 900.0, "{waits:?}");
}

#[test]
fn a_cloud_build_reclaims_an_idle_target_beside_an_unrelated_checkout_reader() {
    let f = RebasingGate::with_headroom(6 * GB, true, None, 10 * GB);
    let run = f.run_checks(&options(false), |checks, ctx, options| {
        checks.run(ctx, &f.tree, &[name("rust:tests")], options)
    });

    assert_eq!(outcome(&run, "rust:tests"), Outcome::Pass);
    assert!(!f.room.lint_cache.exists());
    assert!(f.room.reader.lock().unwrap().is_some());
    assert_eq!(*f.room.paused.lock().unwrap(), Duration::ZERO);
}

#[test]
fn a_rebased_mixed_gate_reclaims_the_lint_target_when_its_reader_finishes() {
    let f = RebasingGate::new(4_800_000_000, true, true);
    let gate = f.run();
    assert!(gate.run.passed(), "{gate:?}");
    assert_eq!(outcome(&gate.run, "rust:tests"), Outcome::Pass);
    assert!(!f.room.lint_cache.exists());
    assert_eq!(f.world.launcher.commands("make").len(), 1);
    // The wait for the reader and the time spent deleting are separate records, and neither
    // counts as a wait for space, which no other build could have freed.
    let waits = f.waits();
    assert_eq!(
        waits.keys().collect::<Vec<_>>(),
        ["land:disk-reclaim", "land:tree-cleanup"]
    );
    assert!(waits["land:tree-cleanup"].0 > 1.0, "{waits:?}");
    let (seconds, why) = &waits["land:disk-reclaim"];
    // The fake clock advances once before measuring the output and once before deleting it.
    assert!((*seconds - 2.0).abs() < 0.01, "{waits:?}");
    assert!(why.contains("with 1.8 GB free"), "{why}");
}

/// The gate runs again after a rebase. The checkout is as short as before, and the first pass
/// deleted all that it could, so the second neither measures the outputs again nor waits for
/// the check that is reading them.
#[test]
fn a_gate_does_not_repeat_a_fruitless_cleanup_at_the_same_free_space() {
    let f = RebasingGate::new(3 * GB, false, false);
    assert_eq!(outcome(&f.run().run, "rust:tests"), Outcome::Incomplete);
    let reader = crate::trees::command_lock(&f.build_tree.repo).unwrap();
    reader.lock_shared().unwrap();
    assert_eq!(outcome(&f.run().run, "rust:tests"), Outcome::Incomplete);
    assert_eq!(*f.room.paused.lock().unwrap(), Duration::ZERO);
    let DiskObservation::Refused {
        reclaimed_bytes,
        reason,
        ..
    } = f.refusal()
    else {
        panic!("expected a disk refusal");
    };
    assert_eq!(reclaimed_bytes, 0);
    assert!(
        reason.contains("no eligible configured outputs remain"),
        "{reason}"
    );

    // Outputs that a later build writes are worth another cleanup, once the reader is done.
    fs::create_dir_all(f.room.lint_cache.parent().unwrap()).unwrap();
    fs::write(&f.room.lint_cache, [1; 3072]).unwrap();
    drop(reader);
    assert_eq!(outcome(&f.run().run, "rust:tests"), Outcome::Incomplete);
    assert!(!f.room.lint_cache.exists());
}

/// Free space rises and falls again between gates while the targets stay as they were. A check
/// reads the tree meanwhile, so a gate that tried to clean them again would wait for it.
#[test]
fn a_gate_does_not_clean_unchanged_targets_again_when_free_space_fluctuates() {
    let f = RebasingGate::new(3 * GB, false, false);
    let gate = |free| {
        f.room.remaining.store(free, Ordering::Relaxed);
        assert_eq!(outcome(&f.run().run, "rust:tests"), Outcome::Incomplete);
    };
    gate(3 * GB);
    let reader = crate::trees::command_lock(&f.build_tree.repo).unwrap();
    reader.lock_shared().unwrap();
    gate(4_500_000_000);
    gate(3 * GB);
    assert_eq!(*f.room.paused.lock().unwrap(), Duration::ZERO);
    let waits = f.waits();
    assert!(!waits.contains_key("land:tree-cleanup"), "{waits:?}");
    assert!(!waits.contains_key("land:disk-space"), "{waits:?}");

    // A write to the targets is worth another cleanup, once the reader is done.
    // A trim reads only the profiles that Cargo marked with a fingerprint folder.
    let profile = f.build_tree.repo.join("target/debug");
    fs::create_dir_all(profile.join(".fingerprint")).unwrap();
    let cache = profile.join("incremental/a-1/s-1/dep-graph.bin");
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(&cache, [1; 3072]).unwrap();
    drop(reader);
    gate(3 * GB);
    assert!(!cache.exists());
}

#[test]
fn a_rebased_mixed_gate_records_the_guard_when_it_cannot_reclaim() {
    let f = RebasingGate::new(4_800_000_000, true, false);
    let gate = f.run();
    assert_eq!(outcome(&gate.run, "rust:tests"), Outcome::Incomplete);
    assert!(f.room.lint_cache.is_file());
    assert!(f.world.launcher.commands("make").is_empty());
    let DiskObservation::Refused {
        admission,
        reclaimable_bytes,
        reclaimed_bytes,
        reason,
    } = f.refusal()
    else {
        panic!("expected a disk refusal");
    };
    assert_eq!(admission.product, "rust-tests");
    assert_eq!(admission.free_bytes, FREE);
    assert_eq!(admission.predicted_growth_bytes, MEASURED + MEASURED / 4);
    assert_eq!(admission.measured_growth_bytes, Some(MEASURED));
    assert_eq!(reclaimable_bytes, Some(3072));
    assert_eq!(reclaimed_bytes, 0);
    assert!(reason.contains("shared tree command lock"), "{reason}");
}

#[test]
fn a_rebased_mixed_gate_records_the_final_space_when_the_cache_is_too_small() {
    let f = RebasingGate::new(3 * GB, false, false);
    let gate = f.run();
    assert_eq!(outcome(&gate.run, "rust:tests"), Outcome::Incomplete);
    assert!(f.world.launcher.commands("make").is_empty());
    let DiskObservation::Refused {
        admission,
        reclaimable_bytes,
        reclaimed_bytes,
        reason,
    } = f.refusal()
    else {
        panic!("expected a disk refusal");
    };
    assert_eq!(admission.free_bytes, 3 * GB);
    assert_eq!(reclaimable_bytes, Some(0));
    assert_eq!(reclaimed_bytes, 3072);
    assert!(
        reason.contains("no eligible configured outputs remain"),
        "{reason}"
    );
    let output = fs::read_to_string(&gate.run.build_failures[0].1).unwrap();
    assert!(output.contains("3000000000 free bytes"), "{output}");
    assert!(
        super::super::verbs::gate_lines(&gate)
            .iter()
            .any(|(_, line)| {
                line.contains("3000000000 free bytes") && line.contains("0 reclaimable bytes")
            })
    );
}

#[test]
fn a_cloud_landing_reclaims_an_idle_target_beside_a_running_build_without_disk_space_wait() {
    let mut f = RebasingGate::with_headroom(12 * GB, false, None, 10 * GB);
    // Above half headroom (5 GB) and above measured growth (4.7 GB), so prepare-time reclaim
    // skips it, while admission still needs 5.875 GB + 4 GB reserved = 9.875 GB.
    Arc::get_mut(&mut f.room).unwrap().before_reclaim = 7 * GB;
    let options = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ..options(false)
    };
    let run = f.run_checks_with_builds(
        &options,
        |builds| {
            builds.hold_other_build();
            builds.reserve_other_build(4 * GB, 7 * GB);
        },
        |checks, ctx, options| checks.run(ctx, &f.tree, &[name("rust:tests")], options),
    );

    assert_eq!(outcome(&run, "rust:tests"), Outcome::Pass);
    assert!(!f.room.lint_cache.exists());
    assert_eq!(
        fs::read_to_string(f.build_tree.repo.join("target/debug/kept-test")).unwrap(),
        "seeded tests",
    );
    assert_eq!(*f.room.paused.lock().unwrap(), Duration::ZERO);
    let waits = f.waits();
    assert!(!waits.contains_key("land:disk-space"), "{waits:?}");
}

/// One request for room trims the target and then discards the lint target inside it. The
/// gate above measures on other threads, so this asks for the room directly to count walks.
/// A request looks at the trim record before and after it takes the tree's lock. Changed
/// targets are walked for the first look only, and once more to record the new trim.
#[test]
fn a_request_for_room_walks_changed_targets_once_before_trimming() {
    let f = RebasingGate::new(3 * GB, false, false);
    let trees = &f.build_tree.trees;
    let request = |free| {
        count_target_walks(|| {
            trees
                .reclaim_for_room(&f.tree, (free, 100 * GB), &BTreeSet::new(), || false)
                .unwrap()
        })
    };
    request(50 * GB);
    fs::create_dir_all(f.build_tree.repo.join("target/debug/added")).unwrap();

    let (result, walks) = request(GB);
    assert!(matches!(result, RoomReclaim::Cleaned(0)));
    assert_eq!(walks, 2);
    // The new record holds this free space, so the next request stops without a walk.
    assert_eq!(request(GB).1, 0);
}

#[test]
fn a_request_for_room_walks_a_discarded_target_only_as_part_of_the_trim() {
    let f = RebasingGate::new(3 * GB, false, false);
    let trees = &f.build_tree.trees;
    let lint = BTreeSet::from(["target/clippy".to_owned()]);
    let request = || {
        count_size_scans(|| {
            trees
                .reclaim_for_room(&f.tree, (FREE, GB), &lint, || true)
                .unwrap()
        })
    };

    let reader = crate::trees::command_lock(&f.build_tree.repo).unwrap();
    reader.lock_shared().unwrap();
    let (held, scans) = request();
    assert!(matches!(held, RoomReclaim::Blocked(_)));
    assert!(scans.is_empty(), "{scans:?}");
    assert!(f.room.lint_cache.is_file());
    drop(reader);

    let (result, scans) = request();
    assert!(matches!(result, RoomReclaim::Cleaned(3072)));
    assert!(!f.room.lint_cache.exists());
    let target = f.build_tree.repo.join("target");
    assert!(target.join("debug/kept-test").is_file());
    assert!(scans.contains(&target), "{scans:?}");
    assert!(!scans.contains(&target.join("clippy")), "{scans:?}");
}

/// A landing discards a 3 GB output whose program is a hard link to the one in `target`. No
/// space comes back, so the trim that found nothing to delete still stands. Counting the 3 GB
/// as freed made the next request measure every target again.
#[cfg(unix)]
#[test]
fn discarding_hard_links_frees_nothing_and_does_not_repeat_a_trim() {
    let f = RebasingGate::new(3 * GB, false, false);
    let trees = &f.build_tree.trees;
    let outputs = ["target", "client/target"].map(str::to_owned);
    trees.config().compiled_outputs.set(outputs.into());
    let program = f.build_tree.repo.join("target/debug/client");
    let file = File::create(&program).unwrap();
    file.set_len(3 * GB).unwrap();
    let client = f.build_tree.repo.join("client/target");
    fs::create_dir_all(&client).unwrap();
    fs::hard_link(&program, client.join("client")).unwrap();
    let request = |candidates: &[&str]| {
        let candidates = candidates.iter().map(|&dir| dir.to_owned()).collect();
        count_size_scans(|| {
            trees
                .reclaim_for_room(&f.tree, (FREE, GB), &candidates, || true)
                .unwrap()
        })
    };
    let (result, _) = request(&["client/target"]);
    assert!(client.join("client").is_file());
    assert!(matches!(result, RoomReclaim::Cleaned(0)));

    let freed = trees.discard_output(&f.tree, "client/target").unwrap();
    assert!(!client.exists());
    let (result, scans) = request(&[]);
    assert!(scans.is_empty(), "{scans:?}");
    assert!(matches!(result, RoomReclaim::Cleaned(0)));
    assert_eq!(freed, 0);
}

#[cfg(unix)]
#[path = "cloud_outside_room.rs"]
mod outside;
