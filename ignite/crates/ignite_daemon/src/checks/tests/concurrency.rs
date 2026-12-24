//! Families are listed and run on threads of their own, so the products they need build at
//! once, in the landing gate as outside it.

use std::sync::Condvar;
use std::time::Duration;

use ignite_core::traits::{BuildFor, BuildResult, Builds};

use super::*;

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
