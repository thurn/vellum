//! A landing lists two families with programs and runs a third with one of them.
use super::*;
use crate::build::programs;

pub(super) fn manifest() -> String {
    let mut text = String::from(
        r#"
[product.tests]
dir = "game"
build = "cargo test --no-run {packages}"
inputs = ["crate-closure"]
outputs = ["target"]
test_programs = { player = "core", dump = "cards" }
"#,
    );
    for bin in ["player", "dump"] {
        writeln!(
            text,
            r#"
[product.{bin}]
dir = "game"
build = "cargo build --locked --profile test -p core -p cards --lib --bin {bin}"
inputs = ["crate-lib:cards", "crate-lib:core"]
outputs = ["target"]
programs = ["target/{bin}"]
"#
        )
        .unwrap();
    }
    for (family, bin) in [("play", "player"), ("cases", "dump"), ("text", "dump")] {
        writeln!(
            text,
            r#"
[family.{family}]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["{bin}"]
list = "lister"
run = "runner {{checks}}"
inputs = ["game/cards"]
"#
        )
        .unwrap();
        if family == "text" {
            text.push_str("list_needs = []\n");
        }
    }
    text
}

#[test]
fn gate_reuses_both_programs_across_a_test_build_and_rebuilds_after_a_card_edit() {
    // One extra quiet flag prevents the two requests from combining without
    // changing the programs or the checks. Compare both paths on the same edits.
    let separate = manifest().replacen("--locked", "--locked --quiet", 1);
    assert_eq!(replay(&separate), [2, 1, 0, 2]);
    assert_eq!(replay(&manifest()), [1, 1, 0, 1]);
}

/// A tree whose landing gate runs every check of [`manifest`] again each time it is asked.
pub(super) struct Gates {
    pub(super) world: World,
    ctx: Context,
    checks: Arc<Checks>,
    builds: Arc<BuildManager>,
    compiler: Arc<DisjointLauncher>,
}

impl Gates {
    pub(super) fn new(products: &str) -> Self {
        let (world, mut ctx, _, builds, compiler) = workspace(products);
        let mut trees = workspace_trees_packages(&world, &["core", "cards"]);
        trees.changed.push("game/cards/src/lib.rs".into());
        let checks = daemon(
            &world,
            ignite_store::local::open_in_memory().unwrap(),
            trees,
        );
        ctx.launcher = world.launcher.clone();
        *world.launcher.listing.lock().unwrap() =
            "{\"check\":\"play:a\"}\n{\"check\":\"cases:b\"}\n{\"check\":\"text:c\"}\n".into();
        Self {
            world,
            ctx,
            checks,
            builds,
            compiler,
        }
    }

    /// Runs the gate, whose three checks must pass on programs that hold `expected`. Returns
    /// how many Cargo builds it ran.
    pub(super) fn run(&self, expected: &str) -> usize {
        let tree = TreeId::new("tree-01").unwrap();
        let options = RunOptions {
            class: Class::Land,
            verb: "land".into(),
            stage: RunStage::Gate,
            ..options(true)
        };
        let gated = self.checks.gate(&self.ctx, &tree, &options);
        let run = &gated.run;
        assert!(run.passed(), "{gated:?}");
        for check in ["play:a", "cases:b", "text:c"] {
            assert!(
                run.outcomes.contains(&(name(check), Outcome::Pass)),
                "missing {check}: {gated:?}"
            );
        }
        let mut runners = self.world.launcher.runs.lock().unwrap();
        let mut runs = 0;
        for spec in runners.drain(..).filter(|spec| spec.args[0] == "runner") {
            let bin = if spec.args[1] == "play:a" {
                "player"
            } else {
                "dump"
            };
            let (_, paths) = spec
                .env
                .iter()
                .find(|(k, _)| k == crate::build::programs::PROGRAMS_ENV)
                .unwrap();
            let snapshot = std::env::split_paths(paths).next().unwrap();
            let exe = format!("{bin}{}", std::env::consts::EXE_SUFFIX);
            assert_eq!(
                fs::read_to_string(snapshot.join("target").join(exe)).unwrap(),
                expected
            );
            runs += 1;
        }
        assert_eq!(runs, 3);
        let calls = std::mem::take(&mut *self.compiler.builds.lock().unwrap());
        let bins: BTreeSet<_> = calls
            .iter()
            .flat_map(|args| args.windows(2))
            .filter(|p| p[0] == "--bin")
            .map(|p| p[1].as_str())
            .collect();
        assert!(calls.is_empty() || bins == BTreeSet::from(["player", "dump"]));
        calls.len()
    }
}

/// Count Cargo commands for the first gate, the intervening test build, the
/// unchanged gate and the gate after editing a card, in that order.
fn replay(products: &str) -> [usize; 4] {
    let gates = Gates::new(products);
    let world = &gates.world;
    let first = gates.run(CARDS_V1);
    let tree = TreeId::new("tree-01").unwrap();
    assert!(matches!(
        gates.builds.ensure(&tree, "tests", &[]),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    let tests = std::mem::take(&mut *gates.compiler.builds.lock().unwrap()).len();
    for bin in ["player", "dump"] {
        let exe = format!("{bin}{}", std::env::consts::EXE_SUFFIX);
        let live = world.dir.join("target").join(exe);
        // A second name for the program, as a hard-linked snapshot is, on every host.
        let linked = live.with_extension("linked");
        fs::hard_link(&live, &linked).unwrap();
        replace_program(&live, "other build");
        assert_eq!(fs::read_to_string(linked).unwrap(), CARDS_V1);
    }
    let recheck = gates.run(CARDS_V1);
    change_file(
        world,
        "game/cards/src/lib.rs",
        "game/cards",
        CARDS_CODE,
        'c',
    );
    [first, tests, recheck, gates.run(CARDS_CODE)]
}

/// Asks for each of `bins` with the card source at `version`, checks that the program a command
/// would run was built from that source, and returns the binaries Cargo was asked to build.
fn request(
    (world, builds, compiler): (&World, &BuildManager, &DisjointLauncher),
    version: char,
    bins: &[&str],
) -> Vec<String> {
    let source = format!("pub fn version_{version}() {{}}\n");
    change_file(
        world,
        "game/cards/src/lib.rs",
        "game/cards",
        &source,
        version,
    );
    let tree = TreeId::new("tree-01").unwrap();
    for bin in bins {
        let result = builds.ensure(&tree, bin, &[]);
        assert!(
            !matches!(result, ignite_core::traits::BuildResult::Failed { .. }),
            "{result:?}"
        );
        let _check = programs::enter(vec![programs::hold(&world.dir, bin).unwrap().unwrap()]);
        let (_, paths) = programs::variable().unwrap();
        let snapshot = std::env::split_paths(&paths).next().unwrap();
        let exe = format!("{bin}{}", std::env::consts::EXE_SUFFIX);
        let ran = fs::read_to_string(snapshot.join("target").join(exe)).unwrap();
        assert_eq!(ran, source, "{bin} at {version}");
    }
    std::mem::take(&mut *compiler.builds.lock().unwrap())
        .iter()
        .map(|args| args.last().unwrap().clone())
        .collect()
}

/// A landing builds one program, then both, then only the other as the tip advances twice,
/// and then returns to its first inputs.
#[test]
fn inputs_that_return_after_two_other_builds_do_not_compile_again() {
    let (world, _, _, builds, compiler) = workspace(&manifest());
    let at = (&world, &*builds, &*compiler);
    assert_eq!(request(at, 'b', &["player"]), ["player"]);
    assert_eq!(request(at, 'b', &["player", "dump"]), ["dump"]);
    assert_eq!(request(at, 'c', &["dump"]), ["dump"]);
    assert_eq!(request(at, 'd', &["dump"]), ["dump"]);
    // Neither program's inputs are new, so nothing is compiled.
    assert!(request(at, 'b', &["player", "dump"]).is_empty());
    // A card edit still replaces both.
    assert_eq!(request(at, 'e', &["player", "dump"]), ["player", "dump"]);
}

/// The card crate is an input of `player` alone here, so an edit to it says nothing about `dump`,
/// while both products still combine into one Cargo build when both are pending.
#[test]
fn an_edit_to_one_programs_inputs_leaves_the_other_current() {
    let both = r#"inputs = ["crate-lib:cards", "crate-lib:core"]
outputs = ["target"]
programs = ["target/dump"]"#;
    let text = manifest();
    assert!(text.contains(both));
    let core = both.replace(r#""crate-lib:cards", "#, "");
    let (world, _, _, builds, compiler) = workspace(&text.replace(both, &core));
    let tree = TreeId::new("tree-01").unwrap();
    let other = tree.clone();
    let (queued, join) = overlap(&builds, &compiler, move |builds| {
        builds.ensure(&other, "dump", &[]);
    });
    *compiler.while_queued.lock().unwrap() = Some(queued);
    builds.ensure(&tree, "player", &[]);
    for bin in ["player", "dump"] {
        builds.ensure(&tree, bin, &[]);
    }
    join();
    assert_eq!(built(&compiler), [["player", "dump"]]);
    let ask = |bins: &[&str]| {
        for bin in bins {
            builds.ensure(&tree, bin, &[]);
        }
        std::mem::take(&mut *compiler.builds.lock().unwrap())
            .iter()
            .map(|args| args.last().unwrap().clone())
            .collect::<Vec<_>>()
    };
    let cards = "game/cards/src/lib.rs";
    change_file(&world, cards, "game/cards", CARDS_CODE, 'c');
    assert!(ask(&["dump"]).is_empty());
    assert_eq!(ask(&["player", "dump"]), ["player"]);
}

type Overlap = (Box<dyn FnOnce() + Send>, Box<dyn FnOnce()>);

/// Runs `work` on a thread of its own, and returns once it waits for the running build or has
/// started one itself. Call the returned joiner before another edit or overlapping request so
/// the previous thread cannot still be counted in `builds.waiting()`.
fn overlap(
    builds: &Arc<BuildManager>,
    compiler: &Arc<DisjointLauncher>,
    work: impl FnOnce(&BuildManager) + Send + 'static,
) -> Overlap {
    let (builds, compiler) = (Arc::clone(builds), Arc::clone(compiler));
    let (send, recv) = std::sync::mpsc::channel();
    let queued = Box::new(move || {
        assert_eq!(builds.waiting(), (0, 0));
        let manager = Arc::clone(&builds);
        let asking = std::thread::spawn(move || work(&manager));
        while builds.waiting() == (0, 0)
            && compiler.builds.lock().unwrap().is_empty()
            && !asking.is_finished()
        {
            std::thread::yield_now();
        }
        let _ = send.send(asking);
    });
    let join = Box::new(move || {
        if let Ok(asking) = recv.recv() {
            asking.join().unwrap();
        }
    });
    (queued, join)
}

/// What a command that needs `bin` would run.
fn runs(world: &World, bin: &str) -> String {
    let _check = programs::enter(vec![programs::hold(&world.dir, bin).unwrap().unwrap()]);
    let (_, paths) = programs::variable().unwrap();
    let snapshot = std::env::split_paths(&paths).next().unwrap();
    let exe = format!("{bin}{}", std::env::consts::EXE_SUFFIX);
    fs::read_to_string(snapshot.join("target").join(exe)).unwrap()
}

/// The `--bin` targets of each Cargo build since the last call.
fn built(compiler: &DisjointLauncher) -> Vec<Vec<String>> {
    std::mem::take(&mut *compiler.builds.lock().unwrap())
        .iter()
        .map(|args| {
            let bins = args.windows(2).filter(|pair| pair[0] == "--bin");
            bins.map(|pair| pair[1].clone()).collect()
        })
        .collect()
}

/// One family's program waits for cores when others ask for its sibling and for the program
/// itself. Each used to compile: the sibling's build went first with a Cargo command of its own.
#[test]
fn a_program_asked_for_while_its_sibling_waits_for_cores_is_built_with_it() {
    let (world, _, _, builds, compiler) = workspace(&manifest());
    let tree = TreeId::new("tree-01").unwrap();
    let ask = |(queued, join): Overlap, first: &str| {
        *compiler.while_queued.lock().unwrap() = Some(queued);
        builds.ensure(&tree, first, &[]);
        // Joins the sibling's request, whichever build answered it.
        for bin in ["player", "dump", "player"] {
            builds.ensure(&tree, bin, &[]);
        }
        join();
        built(&compiler)
    };
    let request = |bin: &'static str| {
        let tree = tree.clone();
        overlap(&builds, &compiler, move |builds| {
            builds.ensure(&tree, bin, &[]);
        })
    };

    assert_eq!(ask(request("dump"), "player"), [["player", "dump"]]);
    assert_eq!(runs(&world, "player"), CARDS_V1);
    assert_eq!(runs(&world, "dump"), CARDS_V1);

    // An edit makes both old. They are built together from the new source.
    let cards = "game/cards/src/lib.rs";
    change_file(&world, cards, "game/cards", CARDS_CODE, 'c');
    assert_eq!(ask(request("player"), "dump"), [["dump", "player"]]);
    assert_eq!(runs(&world, "player"), CARDS_CODE);
    assert_eq!(runs(&world, "dump"), CARDS_CODE);
}

/// A program of the same sources with other features cannot share the command or the binary, as
/// for a client built with and without its window. Each is still built only once.
#[test]
fn programs_with_other_features_are_built_apart_and_once() {
    let text = manifest();
    let dump = "--lib --bin dump";
    assert!(text.contains(dump));
    let text = text.replace(dump, "--features window --lib --bin dump");
    let (world, _, _, builds, compiler) = workspace(&text);
    let tree = TreeId::new("tree-01").unwrap();
    let other = tree.clone();
    let (queued, join) = overlap(&builds, &compiler, move |builds| {
        builds.ensure(&other, "dump", &[]);
    });
    *compiler.while_queued.lock().unwrap() = Some(queued);
    for bin in ["player", "dump", "player", "dump"] {
        builds.ensure(&tree, bin, &[]);
    }
    join();
    let mut calls = built(&compiler);
    calls.sort();
    assert_eq!(calls, [["dump"], ["player"]]);
    assert_eq!(runs(&world, "player"), CARDS_V1);
    assert_eq!(runs(&world, "dump"), format!("{CARDS_V1}window"));
}

/// Between two passes of a landing, `staging` gains a file that no program reads and a cleanup
/// for disk room forgets the tree's builds. The second pass used to link both programs again.
#[test]
fn a_second_pass_after_a_cleanup_links_only_programs_whose_inputs_changed() {
    use crate::steps::{Kind, Steps, Work};

    let steps = Steps::new(std::sync::Arc::new(ignite_core::time::SystemClock));
    let work = Work {
        class: Some(Class::Land),
        ..Work::default()
    };
    let activity = steps.begin(Kind::Verb("land".to_owned()), work);
    let _entered = activity.enter();
    let gates = Gates::new(&manifest());
    let tree = TreeId::new("tree-01").unwrap();
    let land = |path: &str, dir: &str, text: &str, version| {
        change_file(&gates.world, path, dir, text, version);
        gates.builds.forget(&tree);
    };
    let first = gates.run(CARDS_V1);
    fs::create_dir_all(gates.world.dir.join("docs")).unwrap();
    land("docs/notes.md", "docs", "Unrelated.", 'b');
    assert_eq!([first, gates.run(CARDS_V1)], [1, 0]);

    // A card and then a rule that landed meanwhile are in the program the checks run.
    land("game/cards/src/lib.rs", "game/cards", CARDS_CODE, 'c');
    assert_eq!(gates.run(CARDS_CODE), 1);
    let rule = "pub fn core() { let _ = 2; }\n";
    land("game/core/src/lib.rs", "game/core", rule, 'd');
    assert_eq!(gates.run(CARDS_CODE), 1);
}
