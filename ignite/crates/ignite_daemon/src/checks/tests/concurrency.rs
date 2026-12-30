//! Families are listed and run on threads of their own, so the products they need build at
//! once, in the landing gate as outside it.

use std::collections::BTreeMap;
use std::sync::Condvar;
use std::time::Duration;

use ignite_core::capacity::Floor;
use ignite_core::time::Timestamp;
use ignite_core::traits::{BuildFor, BuildResult, Builds, Reserve};

use super::*;
use crate::sched::{GrantRequest, Ledger, Limits, PAST_POOL_SECONDS, RECLAIM_SECONDS};

/// How long a build waits for the others before it gives up. It only ends a test that would
/// otherwise hang: a runner that asks for products one at a time never lets them meet.
const HANG: Duration = Duration::from_secs(30);

/// Builds that finish only once `expected` requests have been made. The first request for
/// each product reports the build. A runner that waits for one build before asking for the
/// next gets a failed build when [`HANG`] has passed.
struct MeetingBuilds {
    expected: usize,
    asked: Mutex<Vec<String>>,
    met: Condvar,
}

impl MeetingBuilds {
    fn new(expected: usize) -> Arc<Self> {
        Arc::new(Self {
            expected,
            asked: Mutex::new(Vec::new()),
            met: Condvar::new(),
        })
    }
}

impl Builds for MeetingBuilds {
    fn ensure(&self, _tree: &TreeId, product: &str, _packages: &[String]) -> BuildResult {
        let mut asked = self.asked.lock().unwrap();
        // A product asked for again after the meeting is current.
        if asked.len() >= self.expected {
            return BuildResult::Current;
        }
        let joined = asked.iter().any(|name| name == product);
        asked.push(product.to_owned());
        self.met.notify_all();
        let (asked, timeout) = self
            .met
            .wait_timeout_while(asked, HANG, |asked| asked.len() < self.expected)
            .unwrap();
        drop(asked);
        if timeout.timed_out() {
            return BuildResult::Failed {
                output: PathBuf::from("never met"),
                usage: Usage::default(),
            };
        }
        if joined {
            return BuildResult::Current;
        }
        BuildResult::Built {
            usage: Usage {
                wall_s: 7.0,
                cpu_s: 20.0,
                ..Usage::default()
            },
            units: Vec::new(),
        }
    }

    fn ensure_for(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        _who: &BuildFor,
    ) -> BuildResult {
        self.ensure(tree, product, packages)
    }

    fn has_built(&self, _tree: &TreeId, _product: &str) -> bool {
        true
    }

    fn forget(&self, _tree: &TreeId) {}
}

fn product(name: &str) -> String {
    format!(
        "[product.{name}]\nbuild = \"make {name}\"\ninputs = [\"src\"]\noutputs = [\"{name}\"]\n"
    )
}

fn family(name: &str, needs: &str) -> String {
    format!(
        "[family.{name}]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
         needs = [\"{needs}\"]\nlist = \"lister\"\nrun = \"runner {{checks}}\"\n\
         inputs = [\"src\"]\n"
    )
}

/// `ignite test` of two families, each needing its own product, in a world whose builds are
/// `builds`.
fn test_both(manifest: &str, builds: &Arc<MeetingBuilds>) -> (World, CheckRun) {
    let world = world(manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"alpha:a\"}\n{\"check\": \"beta:b\"}\n".to_owned();
    let ctx = Context {
        builds: builds.clone(),
        ..world.ctx.clone()
    };
    let tree = TreeId::new("tree-01").unwrap();
    let names = [name("alpha:a"), name("beta:b")];
    let run = world.checks.run(&ctx, &tree, &names, &options(false));
    (world, run)
}

/// On 2026-11-19 `ignite test` of a one-line card change built the products of its families
/// one after another, listing each family only after the product before it was built. Two
/// families that need different products now have both built at once.
#[test]
fn the_products_of_two_families_build_at_once() {
    let manifest = [
        product("one"),
        product("two"),
        family("alpha", "one"),
        family("beta", "two"),
    ]
    .concat();
    let builds = MeetingBuilds::new(2);
    let (_, run) = test_both(&manifest, &builds);
    assert!(run.build_failures.is_empty(), "{:?}", run.build_failures);
    assert!(run.passed(), "{run:?}");
    let mut built: Vec<&str> = run.builds.iter().map(|b| b.product.as_str()).collect();
    built.sort_unstable();
    assert_eq!(built, ["one", "two"]);
    // What each family found is added in the families' order, as when they ran in turn.
    let checks: Vec<&str> = run.outcomes.iter().map(|(c, _)| c.as_str()).collect();
    assert_eq!(checks, ["alpha:a", "beta:b"]);
}

/// A replay's `clippy` build waited for the build that lists the Rust tests, 211 to 302 seconds in
/// each pass of a landing on December 24, 2026, because no check ran before every family was
/// listed. The build a family is listed with and the one another family runs with now meet.
#[test]
fn a_replay_builds_for_one_family_while_it_lists_another() {
    use crate::land::env::{ChecksGate, GateTree, LandGate};
    let manifest = [
        product("one").replace("outputs", "compiles = true\noutputs"),
        product("two").replace("outputs", "compiles = true\noutputs"),
        family("alpha", "one"),
        family("beta", "two").replace("list =", "list_needs = []\nlist ="),
    ]
    .concat();
    let builds = MeetingBuilds::new(2);
    let world = world(&manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"alpha:a\"}\n{\"check\": \"beta:b\"}\n".to_owned();
    let ctx = Context {
        builds: builds.clone(),
        ..world.ctx.clone()
    };
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let named = [name("alpha:a"), name("beta:b")];
    let verdicts = gate.run_checks(&ctx, &tree, &named, &options(false));
    let found: Vec<_> = verdicts
        .iter()
        .map(|v| (v.check.as_str(), v.outcome))
        .collect();
    assert_eq!(
        found,
        [("alpha:a", Outcome::Pass), ("beta:b", Outcome::Pass)]
    );
}

/// Families that share a compiled product stay in one part, so that their packages are built by
/// one command. A product that compiles nothing joins no families.
#[test]
fn only_families_that_share_a_compiled_product_are_prepared_together() {
    let shared = "[product.env]\nbuild = \"sync\"\ninputs = [\"src\"]\noutputs = [\"env\"]\n";
    let manifest = [
        shared.to_owned(),
        product("one").replace("outputs", "compiles = true\noutputs"),
        product("two").replace("outputs", "compiles = true\noutputs"),
        family("alpha", "one"),
        family("beta", "env"),
        family("delta", "env"),
        family("gamma", "one\", \"two"),
        family("omega", "two").replace("list =", "list_needs = [\"env\"]\nlist ="),
    ]
    .concat();
    let world = world(&manifest, &[], FakeHistory::default());
    let families = ["alpha", "beta", "delta", "gamma", "omega"];
    let parts = world.checks.apart(&families, |part, _| part.join(" "));
    let parts: Vec<String> = parts.into_iter().map(|(part, _)| part).collect();
    assert_eq!(parts, ["alpha gamma omega", "beta", "delta"]);
}

/// Two families can proceed after building one product, and the caller that built it reports
/// and records the build once.
#[test]
fn a_build_two_families_share_is_reported_once() {
    let manifest = [
        product("one"),
        family("alpha", "one"),
        family("beta", "one"),
    ]
    .concat();
    let builds = MeetingBuilds::new(2);
    let (world, run) = test_both(&manifest, &builds);
    assert!(run.passed(), "{run:?}");
    let built: Vec<&str> = run.builds.iter().map(|b| b.product.as_str()).collect();
    assert_eq!(built, ["one"]);
    let recorded = world
        .hub
        .stored_records()
        .into_iter()
        .filter(|r| r.verb == "build")
        .count();
    assert_eq!(recorded, 1);
}

/// On 2026-11-19 `ignite check` of a one-card comment change listed its families one after
/// another and built each product only when the listing reached the family that needed it. The
/// landing gate now builds every product its families need to be listed at once.
#[test]
fn the_gate_builds_the_products_its_listings_need_at_once() {
    let manifest = [
        product("one"),
        product("two"),
        family("alpha", "one"),
        family("beta", "two"),
    ]
    .concat();
    let builds = MeetingBuilds::new(2);
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"alpha:a\"}\n{\"check\": \"beta:b\"}\n".to_owned();
    let ctx = Context {
        builds: builds.clone(),
        ..world.ctx.clone()
    };
    let tree = TreeId::new("tree-01").unwrap();
    let options = RunOptions {
        verb: "check".to_owned(),
        ..options(false)
    };

    let gated = world.checks.gate(&ctx, &tree, &options);

    assert!(gated.run.build_failures.is_empty(), "{gated:?}");
    let mut built: Vec<&str> = gated
        .run
        .builds
        .iter()
        .map(|b| b.product.as_str())
        .collect();
    built.sort_unstable();
    assert_eq!(built, ["one", "two"]);
    assert_eq!(world.launcher.commands("lister").len(), 2);
}

/// A benchmark family whose adapter builds the app inside its virtual machine guest held every
/// product in the tree exclusively while its checks ran, eight minutes in a release train's
/// first round, and every build the round asked for meanwhile waited for it. With its resource
/// in `[checks] compile_inside`, its checks hold only what they need, and a build can take the
/// tree's products while they run. With the key empty they hold the tree as before.
#[test]
fn a_family_that_compiles_inside_its_resource_leaves_the_tree_to_builds() {
    let manifest = "[family.guest]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
         platforms = \"any\"\nneeds = []\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
         inputs = [\"src\"]\ncompiles_in_adapter = true\nresources = [\"vm\"]\n";
    for (compile_inside, free) in [(vec!["vm".to_owned()], true), (Vec::new(), false)] {
        let mut world = world(manifest, &[], FakeHistory::default());
        world.ctx.config.checks.compile_inside = compile_inside;
        if let Some(machine) = world.ctx.config.machine.get_mut("local") {
            machine.resources.insert("vm".to_owned(), 1);
        }
        *world.launcher.listing.lock().unwrap() = "{\"check\": \"guest:a\"}".to_owned();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (dir, record) = (world.dir.clone(), Arc::clone(&seen));
        *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
            let probe = crate::build::product_lock(&dir).unwrap();
            let took = probe.try_lock().is_ok();
            record.lock().unwrap().push(took);
        }));

        let run = run(&world, &["guest:a"]);

        assert!(run.passed(), "{run:?}");
        assert_eq!(*seen.lock().unwrap(), [free], "compile_inside {free}");
    }
}

/// Builds of `one`, which is ready once `two` has been asked for, and of `two`, which takes until
/// a listing has started or the command says it waits for `two`.
struct SlowSecond {
    launcher: Arc<ScriptLauncher>,
    work: Arc<crate::steps::Activity>,
    two_asked: Mutex<bool>,
    met: Condvar,
    /// How many listings had started when `two` was built.
    listed_first: Mutex<Option<usize>>,
}

impl Builds for SlowSecond {
    fn ensure(&self, _tree: &TreeId, product: &str, _packages: &[String]) -> BuildResult {
        if product == "one" {
            let asked = self.two_asked.lock().unwrap();
            let (_asked, timeout) = self
                .met
                .wait_timeout_while(asked, HANG, |asked| !*asked)
                .unwrap();
            assert!(!timeout.timed_out(), "`two` was never asked for");
            return BuildResult::Current;
        }
        if self.listed_first.lock().unwrap().is_some() {
            return BuildResult::Current;
        }
        *self.two_asked.lock().unwrap() = true;
        self.met.notify_all();
        let begun = std::time::Instant::now();
        let listed = || self.launcher.commands("lister").len();
        let waits = || {
            let waits = self.work.waits();
            waits.iter().any(|wait| wait.contains("the build of two"))
        };
        while listed() == 0 && !waits() {
            assert!(begun.elapsed() < HANG, "`alpha` neither listed nor waited");
            std::thread::yield_now();
        }
        *self.listed_first.lock().unwrap() = Some(listed());
        BuildResult::Current
    }
}

/// In the first round of train 37 (December 24, 2026) the listing of `client-interface` started
/// while the builds of `client` and `client-tests` waited for a directory it reads, and held them
/// for 230 seconds. A tip round's listing now lets such builds finish first. A landing's listing
/// starts as before, and so does a tip round's when the builds write other directories.
#[test]
fn a_tip_rounds_listing_lets_the_builds_of_what_it_reads_go_first() {
    let product = |name: &str, used: &str| {
        format!(
            "[product.{name}]\ncompiles = true\nbuild = \"make {name}\"\ninputs = [\"src\"]\n\
             outputs = [\"units\", \"{used}\"]\nused_outputs = [\"{used}\"]\n"
        )
    };
    for (class, second, listings) in [
        (Class::Tip, "programs", 0),
        (Class::Tip, "elsewhere", 1),
        (Class::Land, "programs", 1),
    ] {
        let manifest = [
            product("one", "programs"),
            product("two", second),
            family("alpha", "one"),
            family("beta", "two"),
        ]
        .concat();
        let world = world(&manifest, &[], FakeHistory::default());
        *world.launcher.listing.lock().unwrap() =
            "{\"check\": \"alpha:a\"}\n{\"check\": \"beta:b\"}\n".to_owned();
        let steps = crate::steps::Steps::new(world.ctx.clock.clone());
        let work = steps.begin(
            crate::steps::Kind::Verb("tip-round".to_owned()),
            crate::steps::Work::default(),
        );
        let builds = Arc::new(SlowSecond {
            launcher: world.launcher.clone(),
            work: work.clone(),
            two_asked: Mutex::new(false),
            met: Condvar::new(),
            listed_first: Mutex::new(None),
        });
        let ctx = Context {
            builds: builds.clone(),
            ..world.ctx.clone()
        };
        let _entered = work.enter();
        let names = [name("alpha:a"), name("beta:b")];
        let options = RunOptions {
            class,
            ..options(false)
        };
        let tree = TreeId::new("tree-01").unwrap();
        let run = world.checks.run(&ctx, &tree, &names, &options);

        assert!(run.passed(), "{run:?}");
        let first = *builds.listed_first.lock().unwrap();
        assert_eq!(first, Some(listings), "{class:?}, {second}");
    }
}

/// Builds that record their order. `first`, which is ready before `needed` is asked for, takes
/// until `lint` has been built or the command says `lint`'s family waits for another's builds.
struct LateNeeded {
    work: Arc<crate::steps::Activity>,
    order: Mutex<Vec<String>>,
}

impl Builds for LateNeeded {
    fn ensure(&self, _tree: &TreeId, product: &str, _packages: &[String]) -> BuildResult {
        let built = |name: &str| self.order.lock().unwrap().iter().any(|p| p == name);
        if built(product) {
            return BuildResult::Current;
        }
        if product == "first" {
            let begun = std::time::Instant::now();
            let waits = || {
                let waits = self.work.waits();
                waits.iter().any(|wait| wait.contains("to go first"))
            };
            while !built("lint") && !waits() {
                assert!(begun.elapsed() < HANG, "`lint` neither built nor waited");
                std::thread::yield_now();
            }
        }
        self.order.lock().unwrap().push(product.to_owned());
        BuildResult::Current
    }

    fn ensure_for(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        _who: &BuildFor,
    ) -> BuildResult {
        self.ensure(tree, product, packages)
    }

    fn has_built(&self, _tree: &TreeId, _product: &str) -> bool {
        false
    }

    fn forget(&self, _tree: &TreeId) {}
}

/// In the first rounds of release trains 66, 68 and 69 a nine-minute build took the shared build
/// directory first, and the builds that far more checks waited for queued behind it. A product
/// with a later `round_turn` now waits in a tip round for the others, however late they ask,
/// and every check still runs. A landing's builds start as before.
#[test]
fn a_tip_rounds_listing_builds_a_later_turn_after_the_others() {
    let product = |name: &str, turn: u32| {
        format!(
            "[product.{name}]\ncompiles = true\nbuild = \"make {name}\"\ninputs = [\"src\"]\n\
             outputs = [\"units\"]\nround_turn = {turn}\n"
        )
    };
    for (class, expected) in [
        (Class::Tip, ["first", "needed", "lint"]),
        (Class::Land, ["lint", "first", "needed"]),
    ] {
        let beta = family("beta", "first").replace("\"first\"", "\"first\", \"needed\"");
        let manifest = [
            product("lint", 1),
            product("first", 0),
            product("needed", 0),
            family("alpha", "lint"),
            beta,
        ]
        .concat();
        let world = world(&manifest, &[], FakeHistory::default());
        *world.launcher.listing.lock().unwrap() =
            "{\"check\": \"alpha:a\"}\n{\"check\": \"beta:b\"}\n".to_owned();
        let steps = crate::steps::Steps::new(world.ctx.clock.clone());
        let work = steps.begin(
            crate::steps::Kind::Verb("tip-round".to_owned()),
            crate::steps::Work::default(),
        );
        let builds = Arc::new(LateNeeded {
            work: work.clone(),
            order: Mutex::new(Vec::new()),
        });
        let ctx = Context {
            builds: builds.clone(),
            ..world.ctx.clone()
        };
        let _entered = work.enter();
        let names = [name("alpha:a"), name("beta:b")];
        let options = RunOptions {
            class,
            ..options(false)
        };
        let tree = TreeId::new("tree-01").unwrap();
        let run = world.checks.run(&ctx, &tree, &names, &options);

        assert!(run.passed(), "{run:?}");
        assert_eq!(world.launcher.commands("runner").len(), 2, "{class:?}");
        assert_eq!(*builds.order.lock().unwrap(), expected, "{class:?}");
    }
}

/// Cygnus's limits: 8 shared cores with floors of 2 for `tip` and 4 for `batch`, 6 cores kept
/// for tip rounds and 2 for express landings.
fn small_machine() -> Ledger {
    let mut ledger = Ledger::new(Limits {
        cores: 8,
        reserved: 8,
        tip_build: 6,
        floor: Floor { batch: 4, tip: 2 },
        one_session: false,
        resources: BTreeMap::from([("guest".to_owned(), 1)]),
    });
    // The round's first checks hold its reserve, and a landing and a batch command that keep
    // their size hold the shared cores.
    for requests in [
        [round_check(5), round_check(1)],
        [cores_for(Class::Land, 4), cores_for(Class::Batch, 4)],
    ] {
        let asked = requests.map(|request| {
            let cores = request.cores;
            (ledger.enqueue(request, seconds(0.0)), cores)
        });
        let mut started = starts(&mut ledger, 0.0);
        started.sort_unstable();
        assert_eq!(started, asked);
    }
    ledger
}

fn seconds(after: f64) -> Timestamp {
    Timestamp::from_millis(1_800_000_000_000).plus_seconds(after)
}

fn cores_for(class: Class, cores: u32) -> GrantRequest {
    GrantRequest {
        class,
        cores,
        resources: Vec::new(),
        memory_mb: None,
        shrinks: false,
        grows: false,
        cores_file: None,
        reserve: None,
        priority_ticket: None,
        urgency: None,
        run: false,
        beside: None,
    }
}

fn round_check(cores: u32) -> GrantRequest {
    GrantRequest {
        reserve: Some(Reserve::TipRound),
        ..cores_for(Class::Tip, cores)
    }
}

fn growing_check(cores: u32) -> GrantRequest {
    GrantRequest {
        grows: true,
        cores_file: Some("cores".into()),
        ..round_check(cores)
    }
}

fn starts(ledger: &mut Ledger, after: f64) -> Vec<(u64, u32)> {
    let step = ledger.step(seconds(after));
    step.granted.iter().map(|g| (g.id, g.cores)).collect()
}

/// On December 27, 2026 cygnus's tip rounds had waited 652 minutes in a day for cores that
/// grants held and left partly idle. A check now starts on one core after a short wait instead
/// of waiting for one of those grants to end, and grows once cores are free.
#[test]
fn a_rounds_check_starts_beside_full_grants_that_leave_the_cpu_idle() {
    let mut ledger = small_machine();
    ledger.observe(Some(0.6), None);
    let growing = ledger.enqueue(growing_check(5), seconds(1.0));
    let fixed = ledger.enqueue(round_check(5), seconds(1.0));
    assert_eq!(starts(&mut ledger, 1.0), []);
    assert_eq!(starts(&mut ledger, 1.0 + PAST_POOL_SECONDS), [(growing, 1)]);
    // It keeps its thread count, so it waits longer for a start on several cores.
    assert_eq!(starts(&mut ledger, 0.9 + RECLAIM_SECONDS), []);
    assert_eq!(starts(&mut ledger, 1.0 + RECLAIM_SECONDS), [(fixed, 1)]);
    // Four at a time for 8 shared cores.
    let more = [1; 3].map(|cores| ledger.enqueue(round_check(cores), seconds(12.0)));
    assert_eq!(
        starts(&mut ledger, 60.0),
        [(more[0], 1), (more[1], 1)],
        "each is charged against the same CPU reading"
    );
    ledger.observe(Some(0.0), None);
    assert_eq!(starts(&mut ledger, 60.5), []);
    ledger.release(fixed);
    assert_eq!(starts(&mut ledger, 61.0), [(more[2], 1)]);
    // The round's five-core command ends.
    ledger.release(1);
    assert_eq!(ledger.step(seconds(62.0)).resized, [(growing, 5)]);
}

/// The round's extra starts need a CPU reading that shows an idle core for each of them.
#[test]
fn a_rounds_check_waits_while_the_cpu_is_busy() {
    let mut ledger = small_machine();
    let first = ledger.enqueue(round_check(1), seconds(1.0));
    let second = ledger.enqueue(round_check(1), seconds(1.0));
    assert_eq!(starts(&mut ledger, 10.0), [], "before any reading");
    ledger.observe(Some(1.0), None);
    assert_eq!(starts(&mut ledger, 11.0), []);
    ledger.observe(Some(0.9), None);
    assert_eq!(starts(&mut ledger, 12.0), [(first, 1)]);
    ledger.observe(Some(0.9), None);
    assert_eq!(starts(&mut ledger, 13.0), [(second, 1)]);
}

/// Past the first two such starts, a round leaves the last idle core to a landing's build, which
/// starts on it.
#[test]
fn a_rounds_later_extra_starts_leave_an_idle_core_to_landings() {
    let mut ledger = small_machine();
    ledger.observe(Some(0.6), None);
    // Another landing borrows both express cores.
    let borrower = ledger.enqueue(cores_for(Class::Land, 2), seconds(0.5));
    assert_eq!(starts(&mut ledger, 0.5), [(borrower, 2)]);
    let first = [1; 2].map(|cores| ledger.enqueue(round_check(cores), seconds(1.0)));
    assert_eq!(starts(&mut ledger, 3.0), first.map(|id| (id, 1)));
    let check = ledger.enqueue(round_check(1), seconds(4.0));
    let build = GrantRequest {
        shrinks: true,
        cores_file: Some("cores".into()),
        ..cores_for(Class::Land, 4)
    };
    let build = ledger.enqueue(build, seconds(4.0));
    // One of the 16 cores is idle.
    ledger.observe(Some(0.93), None);
    assert_eq!(starts(&mut ledger, 6.0), [(build, 1)]);
    ledger.observe(Some(0.87), None);
    assert_eq!(starts(&mut ledger, 7.0), [(check, 1)]);
}

/// A landing's one-core step starts past the pool while the round holds all of its own such
/// starts, and a landing takes the next shared cores that come free.
#[test]
fn a_rounds_extra_starts_take_nothing_from_landings() {
    let mut ledger = small_machine();
    ledger.observe(Some(0.6), None);
    let checks = [1, 1].map(|cores| ledger.enqueue(round_check(cores), seconds(1.0)));
    assert_eq!(starts(&mut ledger, 3.0), checks.map(|id| (id, 1)));
    let steps = [1, 1].map(|cores| ledger.enqueue(cores_for(Class::Land, cores), seconds(4.0)));
    let landing = ledger.enqueue(cores_for(Class::Land, 4), seconds(4.0));
    assert_eq!(starts(&mut ledger, 6.0), steps.map(|id| (id, 1)));
    // The batch command ends. The two starts past the pool leave all four cores to the landing.
    ledger.release(4);
    assert_eq!(starts(&mut ledger, 7.0), [(landing, 4)]);
}

/// Two checks that need the machine's one guest do not both start past the pool.
#[test]
fn a_rounds_extra_starts_keep_resources_to_their_capacity() {
    let mut ledger = small_machine();
    ledger.observe(Some(0.6), None);
    let guest = GrantRequest {
        resources: vec!["guest".to_owned()],
        ..round_check(1)
    };
    let first = ledger.enqueue(guest.clone(), seconds(1.0));
    let second = ledger.enqueue(guest, seconds(1.0));
    assert_eq!(starts(&mut ledger, 3.0), [(first, 1)]);
    assert_eq!(starts(&mut ledger, 4.0), []);
    ledger.release(first);
    assert_eq!(starts(&mut ledger, 5.0), [(second, 1)]);
}

fn landing_build() -> GrantRequest {
    GrantRequest {
        shrinks: true,
        cores_file: Some("jobs".into()),
        ..cores_for(Class::Land, 4)
    }
}

#[test]
fn a_landing_build_uses_idle_cpu_before_a_full_grant_ends() {
    let mut cloud = Ledger::new(Limits {
        cores: 4,
        reserved: 0,
        tip_build: 0,
        floor: Floor { batch: 0, tip: 0 },
        one_session: true,
        resources: BTreeMap::new(),
    });
    for _ in 0..2 {
        cloud.enqueue(cores_for(Class::Land, 2), seconds(0.0));
    }
    assert_eq!(starts(&mut cloud, 0.0).len(), 2);
    let mut waits = Vec::new();
    for (mut ledger, holder) in [(cloud, 1), (busy_fleet(), 4)] {
        let build = ledger.enqueue(landing_build(), seconds(1.0));
        for tick in 1..=61 {
            if tick == 61 {
                ledger.release(holder);
            }
            ledger.observe(Some(0.75), None);
            let step = ledger.step(seconds(f64::from(tick)));
            if let Some(grant) = step.granted.iter().find(|g| g.id == build) {
                waits.push(grant.queued_s);
                break;
            }
        }
    }
    assert_eq!(waits, [2, 2]);
}

fn busy_fleet() -> Ledger {
    let mut ledger = small_machine();
    // A second landing has already borrowed the two express cores.
    let borrower = ledger.enqueue(cores_for(Class::Land, 2), seconds(0.0));
    assert_eq!(starts(&mut ledger, 0.0), [(borrower, 2)]);
    ledger
}

#[test]
fn tip_verification_gets_the_idle_core_before_a_landing_build() {
    let mut ledger = busy_fleet();
    let build = ledger.enqueue(landing_build(), seconds(1.0));
    let tip = ledger.enqueue(round_check(1), seconds(1.0));
    assert_eq!(starts(&mut ledger, 3.0), []);
    ledger.observe(Some(1.0), None);
    assert_eq!(starts(&mut ledger, 4.0), []);
    ledger.observe(Some(0.9), None);
    assert_eq!(starts(&mut ledger, 5.0), [(tip, 1)]);
    assert_eq!(starts(&mut ledger, 5.1), []);
    ledger.observe(Some(0.9), None);
    assert_eq!(starts(&mut ledger, 6.0), [(build, 1)]);
    ledger.release(4);
    assert_eq!(ledger.step(seconds(7.0)).resized, [(build, 4)]);
}

#[test]
fn a_growing_landing_check_shares_the_extra_start_limit_with_lints() {
    let mut ledger = busy_fleet();
    let fixed = ledger.enqueue(cores_for(Class::Land, 3), seconds(1.0));
    let lint = ledger.enqueue(cores_for(Class::Land, 1), seconds(1.0));
    let check = ledger.enqueue(
        GrantRequest {
            grows: true,
            shrinks: false,
            ..landing_build()
        },
        seconds(1.0),
    );
    ledger.enqueue(landing_build(), seconds(1.0));
    ledger.observe(Some(0.5), None);
    assert_eq!(starts(&mut ledger, 3.0), [(lint, 1), (check, 1)]);
    assert_eq!(starts(&mut ledger, 15.0), []);
    assert!(!ledger.holds(fixed));
}
