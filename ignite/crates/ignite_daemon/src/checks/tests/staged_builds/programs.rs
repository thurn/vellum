//! A landing lists two families with programs and runs a third with one of them.
use super::*;

fn manifest() -> String {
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

/// Count Cargo commands for the first gate, the intervening test build, the
/// unchanged gate and the gate after editing a card, in that order.
fn replay(products: &str) -> [usize; 4] {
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
    let tree = TreeId::new("tree-01").unwrap();
    let options = RunOptions {
        class: Class::Land,
        verb: "land".into(),
        stage: RunStage::Gate,
        ..options(true)
    };
    let gate = |expected: &str| {
        let gated = checks.gate(&ctx, &tree, &options);
        let run = &gated.run;
        assert!(run.passed(), "{gated:?}");
        for check in ["play:a", "cases:b", "text:c"] {
            assert!(
                run.outcomes.contains(&(name(check), Outcome::Pass)),
                "missing {check}: {gated:?}"
            );
        }
        let mut runners = world.launcher.runs.lock().unwrap();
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
    };
    let trace = || std::mem::take(&mut *compiler.builds.lock().unwrap());
    let both = || {
        let calls = trace();
        let bins: BTreeSet<_> = calls
            .iter()
            .flat_map(|args| args.windows(2))
            .filter(|p| p[0] == "--bin")
            .map(|p| p[1].as_str())
            .collect();
        assert_eq!(bins, BTreeSet::from(["player", "dump"]));
        calls.len()
    };
    gate(CARDS_V1);
    let first = both();
    assert!(matches!(
        builds.ensure(&tree, "tests", &[]),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    let tests = trace().len();
    for bin in ["player", "dump"] {
        let exe = format!("{bin}{}", std::env::consts::EXE_SUFFIX);
        let live = world.dir.join("target").join(exe);
        // A second name for the program, as a hard-linked snapshot is, on every host.
        let linked = live.with_extension("linked");
        fs::hard_link(&live, &linked).unwrap();
        replace_program(&live, "other build");
        assert_eq!(fs::read_to_string(linked).unwrap(), CARDS_V1);
    }
    gate(CARDS_V1);
    let recheck = trace().len();
    change_file(
        &world,
        "game/cards/src/lib.rs",
        "game/cards",
        CARDS_CODE,
        'c',
    );
    gate(CARDS_CODE);
    [first, tests, recheck, both()]
}
