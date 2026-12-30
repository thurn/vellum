//! Focused test commands in a tree with no whole-family listing.

use super::*;
use crate::checks::verbs::TestVerb;
use crate::land::env::{ChecksGate, GateTree, LandGate as _};

#[test]
fn focused_filters_share_preparation_until_build_inputs_change() {
    let manifest = SCOPED.replacen(
        r#"inputs = ["crate-closure"]"#,
        r#"inputs = ["crate-closure", "game/ui/src/lib.rs"]"#,
        1,
    );
    let packages = &["core", "cards", "ui"];
    let (world, mut ctx, _, _, compiler) =
        staged_builds::workspace_with_packages(&manifest, packages);
    // The public test verb gets a fresh check runner on each call, as cloud workers can.
    let open = || {
        daemon(
            &world,
            ignite_store::local::open(&world.dir.join("local.db")).unwrap(),
            staged_builds::workspace_trees_packages(&world, packages),
        )
    };
    fs::create_dir_all(world.dir.join("target/debug/deps")).unwrap();
    ctx.launcher = world.launcher.clone();

    let run = |package: &str, case: &str, whole_workspace: bool| {
        *world.launcher.listing.lock().unwrap() = listing(&[package], whole_workspace);
        *world.launcher.nextest_run.lock().unwrap() =
            serde_json::json!({"type": "test", "event": "ok", "name": format!("{package}::{package}${case}")})
                .to_string();
        let check = format!("rs:{package}::{case}");
        let verb = TestVerb {
            checks: open(),
            express: None,
        };
        let reply = verb.run(&ctx, &named::test_request(&world, &[&check]));
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let json = reply.json.unwrap();
        assert_eq!(json["outcomes"].as_array().unwrap().len(), 1, "{json}");
        assert_eq!(json["outcomes"][0]["check"], check);
        let commands = world.launcher.commands("cargo");
        let command = commands.last().unwrap();
        let selection = if whole_workspace {
            vec!["--workspace"]
        } else {
            vec!["-p", package]
        };
        assert_eq!(&command[1..3], ["nextest", "run"], "{check}: {commands:?}");
        assert_eq!(&command[3..3 + selection.len()], selection.as_slice());
        assert_eq!(
            &command[command.len() - 2..],
            ["-E", &format!("(binary_id(={package}) & test(={case}))")]
        );
    };
    let counts = || {
        (
            compiler.builds.lock().unwrap().len(),
            list_commands(&world).len(),
        )
    };

    run("cards", "b1", false);
    assert_eq!(counts(), (1, 1));
    run("core", "a1", false);
    assert_eq!(counts(), (2, 2));
    run("cards", "b2", false);
    assert_eq!(counts(), (2, 2), "the new filter needs no Cargo listing");
    assert!(open().latest_listing("rs").is_none());

    change_file(
        &world,
        "game/ui/src/lib.rs",
        Some("game/ui"),
        "pub fn changed() {}",
        'd',
    );
    run("cards", "b3", false);
    assert_eq!(counts(), (3, 3));

    change_file(
        &world,
        "game/cards/Cargo.toml",
        Some("game/cards"),
        "[features]\nextra = []\n",
        'e',
    );
    compiler
        .solo_feature
        .lock()
        .unwrap()
        .insert("cards".into(), "extra".into());
    run("cards", "b4", true);
    assert_eq!(counts(), (4, 4));
    assert!(compiler.builds.lock().unwrap()[3].contains(&"--workspace".to_owned()));
}

fn listing(packages: &[&str], whole_workspace: bool) -> String {
    let testcases = |names: &[&str]| {
        names
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    serde_json::json!({"ignored": false, "filter-match": {"status": "matches"}}),
                )
            })
            .collect::<BTreeMap<_, _>>()
    };
    let mut suites = BTreeMap::new();
    for (member, cases) in [
        ("cards", &["b1", "b2", "b3", "b4"][..]),
        ("core", &["a1"][..]),
        ("ui", &["c1", "c2"][..]),
    ] {
        if whole_workspace || packages.contains(&member) {
            suites.insert(
                member,
                serde_json::json!({
                    "binary-id": member, "binary-name": member, "package-name": member,
                    "testcases": testcases(cases),
                }),
            );
        }
    }
    serde_json::json!({"rust-suites": suites}).to_string()
}

#[test]
fn overlapping_focused_filters_list_only_missing_packages_and_run_both() {
    let packages = &["core", "cards", "ui"];
    let (world, mut ctx, _, _, compiler) = staged_builds::workspace_with_packages(SCOPED, packages);
    fs::create_dir_all(world.dir.join("target/debug/deps")).unwrap();
    ctx.launcher = world.launcher.clone();
    let run = |tests: &[(&str, &str)], listed: &[&str], whole: bool| {
        // Reopen the listing database for each request, as separate cloud commands do.
        let checks = daemon(
            &world,
            ignite_store::local::open(&world.dir.join("local.db")).unwrap(),
            staged_builds::workspace_trees_packages(&world, packages),
        );
        *world.launcher.listing.lock().unwrap() = listing(listed, whole);
        *world.launcher.nextest_run.lock().unwrap() = tests
            .iter()
            .map(|(package, case)| {
                serde_json::json!({"type": "test", "event": "ok", "name": format!("{package}::{package}${case}")})
                    .to_string() + "\n"
            })
            .collect();
        let expected: Vec<_> = tests.iter().map(|(p, t)| format!("rs:{p}::{t}")).collect();
        let names: Vec<_> = expected.iter().map(String::as_str).collect();
        let verb = TestVerb {
            checks,
            express: None,
        };
        let before = list_commands(&world).len();
        let reply = verb.run(&ctx, &named::test_request(&world, &names));
        let commands = list_commands(&world);
        let selection: Vec<_> = if whole {
            vec!["--workspace"]
        } else {
            listed.iter().flat_map(|p| ["-p", *p]).collect()
        };
        assert_eq!(commands.len(), before + 1, "{commands:?}");
        let expected_command = [
            &["cargo", "nextest", "list"][..],
            &selection,
            &["--message-format", "json"],
        ]
        .concat();
        assert_eq!(commands[before], expected_command);
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let json = reply.json.unwrap();
        let outcomes = json["outcomes"].as_array().unwrap();
        assert_eq!(outcomes.len(), expected.len(), "{json}");
        for check in expected {
            assert!(
                outcomes.iter().any(|outcome| outcome["check"] == check),
                "{json}"
            );
        }
    };
    run(
        &[("core", "a1"), ("cards", "b1")],
        &["cards", "core"],
        false,
    );
    run(&[("cards", "b2"), ("ui", "c1")], &["ui"], false);
    let builds = compiler.builds.lock().unwrap().clone();
    assert_eq!(builds.len(), 2, "{builds:?}");
    assert_eq!(&builds[1][3..], ["-p", "ui", "--tests"]);

    change_file(
        &world,
        "game/cards/Cargo.toml",
        Some("game/cards"),
        "[features]\nextra = []\n",
        'e',
    );
    compiler
        .solo_feature
        .lock()
        .unwrap()
        .insert("cards".into(), "extra".into());
    run(&[("cards", "b3"), ("ui", "c2")], &["cards", "ui"], false);
    assert!(compiler.builds.lock().unwrap()[2].contains(&"cards".to_owned()));
}

fn comparison_workspace(library_tests: bool) -> staged_builds::Workspace {
    let manifest = SCOPED.replace("{packages} --message", "{packages} --tests --message");
    let (world, mut ctx, checks, builds, compiler) = staged_builds::configured_workspace(
        &manifest,
        &["core", "cards"],
        |world| {
            let mut trees = staged_builds::workspace_trees_packages(world, &["core", "cards"]);
            let metadata = serde_json::json!({
                "workspace_root": "/repo/game",
                "packages": [
                    {"name":"core","manifest_path":"/repo/game/core/Cargo.toml","dependencies":[]},
                    {"name":"cards","manifest_path":"/repo/game/cards/Cargo.toml","dependencies":[],
                     "targets":[
                        {"name":"cards","kind":["lib"],"test":library_tests,"src_path":"/repo/game/cards/src/lib.rs"},
                        {"name":"first","kind":["test"],"src_path":"/repo/game/cards/../core/src/lib.rs"},
                        {"name":"second","kind":["test"],"src_path":"/repo/game/cards/src/lib.rs"},
                        {"name":"third","kind":["test"],"src_path":"/repo/game/cards/src/lib.rs"},
                        {"name":"gated","kind":["test"],"required-features":["slow"],
                         "src_path":"/repo/game/cards/src/lib.rs"}
                     ]}
                ]
            });
            trees.graph = CrateGraph::default();
            trees
                .graph
                .add_workspace(&metadata.to_string(), "/repo")
                .unwrap();
            trees
        },
    );
    world
        .git
        .set_object("game/core/src", Oid::new("a".repeat(40)).unwrap());
    ctx.launcher = world.launcher.clone();
    fs::create_dir_all(world.dir.join("target/debug/deps")).unwrap();
    (world, ctx, checks, builds, compiler)
}

fn report_cases(world: &World, binaries: &[&str]) {
    report_test_cases(
        world,
        binaries
            .iter()
            .map(|binary| (format!("cards::{binary}"), "case")),
    );
}

fn report_test_cases<'a>(world: &World, cases: impl IntoIterator<Item = (String, &'a str)>) {
    let mut suites = BTreeMap::new();
    let mut results = String::new();
    for (id, case) in cases {
        let package = id.split("::").next().unwrap();
        let binary = id.rsplit("::").next().unwrap();
        let suite = suites.entry(id.clone()).or_insert_with(|| {
            serde_json::json!({
                "binary-id":id, "binary-name":binary, "package-name":package,
                "testcases":{}
            })
        });
        suite["testcases"][case] =
            serde_json::json!({"ignored":false,"filter-match":{"status":"matches"}});
        let libtest = format!("{package}::{binary}");
        writeln!(
            results,
            r#"{{"type":"test","event":"ok","name":"{libtest}${case}"}}"#
        )
        .unwrap();
    }
    *world.launcher.listing.lock().unwrap() =
        serde_json::json!({"rust-suites": suites}).to_string();
    *world.launcher.nextest_run.lock().unwrap() = results;
}

#[test]
fn overlapping_gate_batches_use_one_target_union_with_the_same_verdicts() {
    let cases = [
        ("cards", "unit::case"),
        ("cards", "root_case"),
        ("cards::first", "case"),
        ("cards::second", "case"),
        ("cards::third", "case"),
    ];
    let report = |world: &World, listing: &[(&str, &str)]| {
        report_test_cases(
            world,
            listing
                .iter()
                .map(|&(suite, case)| (suite.to_owned(), case)),
        );
    };
    let tree_id = TreeId::new("tree-01").unwrap();
    let (world, ctx, checks, _, compiler) = comparison_workspace(true);
    report(&world, &cases);
    let gate = ChecksGate { checks };
    let inventory = gate.run_checks_and_families(
        &ctx,
        &GateTree {
            tree: tree_id.clone(),
            path: world.dir.clone(),
        },
        &[],
        &["rs".into()],
        None,
        &landing(),
    );
    assert_eq!(inventory.len(), cases.len(), "{inventory:?}");
    let full_builds = compiler.builds.lock().unwrap();
    assert_eq!(full_builds.len(), 1, "{full_builds:?}");
    assert!(full_builds[0].iter().any(|arg| arg == "--tests"));

    let first = name("rs:cards::first::case");
    let second = name("rs:cards::second::case");
    let unit = name("rs:cards::unit::case");
    for (last, targets, listing) in [
        (
            unit,
            &["--lib", "--test", "first", "--test", "second"][..],
            &cases[..4],
        ),
        (name("rs:cards::root_case"), &["--tests"][..], &cases[..]),
    ] {
        let (world, ctx, checks, builds, compiler) = comparison_workspace(true);
        report(&world, listing);
        let batches = [
            (1, vec![first.clone(), last.clone()]),
            (2, vec![first.clone(), second.clone()]),
        ];
        let callbacks = crate::checks::BatchCallbacks {
            claim: &|_| true,
            pair: None,
            failed: &|_| {},
            passed: &|_| {},
            stop: None,
        };
        let (run, ran) = checks.run_batches(&ctx, &tree_id, "rs", &batches, &landing(), &callbacks);
        assert_eq!(ran, batches.len());
        let requested: BTreeSet<_> = batches.into_iter().flat_map(|(_, names)| names).collect();
        let expected: BTreeMap<_, _> = inventory
            .iter()
            .filter(|verdict| requested.contains(&verdict.check))
            .map(|verdict| (verdict.check.clone(), verdict.outcome))
            .collect();
        assert_eq!(expected.len(), requested.len());
        assert_eq!(
            run.outcomes.into_iter().collect::<BTreeMap<_, _>>(),
            expected
        );

        let builds_run = compiler.builds.lock().unwrap();
        assert_eq!(builds_run.len(), 1, "{builds_run:?}");
        let commands = world.launcher.commands("cargo");
        assert_eq!(commands.len(), 3, "{commands:?}");
        for command in builds_run.iter().chain(&commands) {
            let mut actual = Vec::new();
            let mut args = command.iter().map(String::as_str);
            while let Some(arg) = args.next() {
                match arg {
                    "--lib" | "--tests" => actual.push(arg),
                    "--test" => actual.extend([arg, args.next().unwrap()]),
                    _ => {}
                }
            }
            assert_eq!(actual, targets, "{command:?}");
        }
        if targets != ["--tests"] {
            use ignite_core::traits::Builds as _;
            assert!(!builds.current(&tree_id, "tests", &["cards".into()]));
            assert!(checks.latest_listing("rs").is_none());
        }
    }
}

#[test]
fn comparison_rebuilds_the_named_binary_when_its_external_source_changes() {
    use ignite_core::traits::Builds as _;
    let (world, ctx, checks, builds, compiler) = comparison_workspace(false);
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let gate = ChecksGate { checks };
    let compare = |which: &str| {
        report_cases(&world, &[which]);
        let check = name(&format!("rs:cards::{which}::case"));
        let result = gate.run_checks(&ctx, &tree, std::slice::from_ref(&check), &landing());
        assert_eq!(result.len(), 1, "{result:?}");
        assert_eq!(result[0].outcome, Outcome::Pass, "{result:?}");
        assert_eq!(result[0].check, check);
        assert!(
            result[0].inputs.contains(&"game/core/src".to_owned()),
            "{result:?}"
        );
        assert!(gate.checks.latest_listing("rs").is_none());
        assert!(!builds.current(&tree.tree, "tests", &["cards".into()]));
        let commands = world.launcher.commands("cargo");
        let [list, run] = &commands[commands.len() - 2..] else {
            panic!("{commands:?}")
        };
        let build_commands = compiler.builds.lock().unwrap();
        for command in [build_commands.last().unwrap(), list, run] {
            assert!(
                command
                    .windows(4)
                    .any(|w| w == ["-p", "cards", "--test", which]),
                "{command:?}"
            );
            assert!(!command.iter().any(|arg| arg == "--tests"));
        }
        assert_eq!(
            run.last().unwrap(),
            &format!("(binary_id(=cards::{which}) & test(=case))")
        );
    };
    compare("first");
    change_file(
        &world,
        "game/core/src/lib.rs",
        Some("game/core/src"),
        "pub fn changed() {}",
        'd',
    );
    compare("first");
    compare("second");
    assert_eq!(compiler.builds.lock().unwrap().len(), 3);

    // A subsequent ordinary listing still has to build and discover both binaries.
    report_cases(&world, &["first", "second"]);
    let all = gate.run_checks_and_families(&ctx, &tree, &[], &["rs".into()], None, &landing());
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all.iter().all(|v| v.outcome == Outcome::Pass));
    assert!(
        compiler
            .builds
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .contains(&"--tests".to_owned())
    );
    assert_eq!(gate.checks.latest_listing("rs").unwrap().checks.len(), 2);
}

#[test]
fn comparison_keeps_discovery_for_unknown_or_ambiguous_names_and_different_features() {
    for (library, binary, different) in [
        (false, "gated", false),
        (false, "other", false),
        (false, "first", true),
    ] {
        let (world, ctx, checks, _, compiler) = comparison_workspace(library);
        if different {
            compiler
                .solo_feature
                .lock()
                .unwrap()
                .insert("cards".into(), "extra".into());
        }
        let tree = GateTree {
            tree: TreeId::new("tree-01").unwrap(),
            path: world.dir.clone(),
        };
        report_cases(&world, &[binary, "second"]);
        let wanted = name(&format!("rs:cards::{binary}::case"));
        let result = ChecksGate { checks }.run_checks(&ctx, &tree, &[wanted], &landing());
        assert_eq!(result.len(), 1, "{result:?}");
        assert_eq!(result[0].outcome, Outcome::Pass, "{result:?}");
        let mut commands = compiler.builds.lock().unwrap().clone();
        commands.extend(world.launcher.commands("cargo"));
        assert_eq!(commands.len(), 3, "{commands:?}");
        for command in commands {
            assert!(command.contains(&"--tests".to_owned()), "{command:?}");
            assert_eq!(
                command.contains(&"--workspace".to_owned()),
                different,
                "{command:?}"
            );
        }
    }
}

#[test]
fn ignite_test_builds_only_the_binaries_that_can_hold_the_named_tests() {
    for (word, suite, case, selected) in [
        // An integration test and a library module of that name spell their checks alike.
        (
            "rs:cards::first::case",
            "cards::first",
            "case",
            &["--lib", "--test", "first"][..],
        ),
        ("rs:cards::tests::case", "cards", "tests::case", &["--lib"]),
        (
            "rs:cards::first::",
            "cards::first",
            "case",
            &["--lib", "--test", "first"],
        ),
        ("rs:cards::", "cards::first", "case", &["--tests"]),
        ("rs:cards::fir", "cards::first", "case", &["--tests"]),
        ("rs:cards::first::c*", "cards::first", "case", &["--tests"]),
        (
            "rs:cards::gated::case",
            "cards::gated",
            "case",
            &["--tests"],
        ),
    ] {
        let (world, ctx, checks, _, compiler) = comparison_workspace(true);
        let listing = serde_json::json!({"rust-suites": {suite: {
            "binary-id": suite, "package-name": "cards",
            "binary-name": suite.rsplit("::").next(),
            "testcases": {case: {"ignored": false, "filter-match": {"status": "matches"}}}
        }}});
        *world.launcher.listing.lock().unwrap() = listing.to_string();
        // Nextest reports a library's test as `<package>::<package>$<test>`.
        let reported = if suite.contains("::") {
            suite.to_owned()
        } else {
            format!("{suite}::{suite}")
        };
        *world.launcher.nextest_run.lock().unwrap() =
            serde_json::json!({"type": "test", "event": "ok", "name": format!("{reported}${case}")})
                .to_string();
        let verb = TestVerb {
            checks,
            express: None,
        };
        let reply = verb.run(&ctx, &named::test_request(&world, &[word]));
        assert_eq!(reply.exit, Exit::Success, "{word}: {}", reply.text);
        let outcomes = reply.json.unwrap()["outcomes"].as_array().unwrap().clone();
        assert_eq!(outcomes.len(), 1, "{word}: {outcomes:?}");
        assert_eq!(outcomes[0]["check"], format!("rs:{suite}::{case}"));
        let mut commands = compiler.builds.lock().unwrap().clone();
        commands.extend(world.launcher.commands("cargo"));
        assert_eq!(commands.len(), 3, "{word}: {commands:?}");
        for command in commands {
            let targets: Vec<&str> = command
                .iter()
                .skip_while(|arg| !["--lib", "--test", "--tests"].contains(&arg.as_str()))
                .take(selected.len())
                .map(String::as_str)
                .collect();
            assert_eq!(targets, selected, "{word}: {command:?}");
        }
    }
}

#[test]
fn a_comparison_cannot_use_a_target_whose_crate_root_differs_on_the_host() {
    use ignite_core::traits::{BuildResult, Builds as _};

    let (_world, _, _, builds, compiler) = comparison_workspace(false);
    let who = crate::checks::products::build_for(&landing(), Some("rs")).who;
    let tree = TreeId::new("tree-01").unwrap();
    let packages = ["cards".to_owned()];
    let request = |path: &str| {
        let targets = [("first".to_owned(), path.to_owned())].into();
        builds.ensure_tests(&tree, "tests", &packages, &targets, &who)
    };
    let built = request("game/core/src/lib.rs");
    assert!(matches!(built, BuildResult::Built { .. }), "{built:?}");
    // Both sources belong to the package. Only one is the root of this target.
    let stale = request("game/cards/src/lib.rs");
    assert!(matches!(stale, BuildResult::Failed { .. }), "{stale:?}");
    assert_eq!(compiler.builds.lock().unwrap().len(), 1);
}

#[test]
fn a_wrapped_nextest_run_selects_the_same_targets_as_a_bare_one() {
    use crate::checks::package_listings::wraps_nextest_run;
    assert!(wraps_nextest_run("cargo nextest run {packages} --tests"));
    assert!(wraps_nextest_run(
        "uv run --quiet --project ../tools python -m vellum_tools.ignite.client tests cargo nextest run {packages} --tests"
    ));
    // A wrapper that picks its own targets cannot take the flags this selection adds.
    assert!(!wraps_nextest_run(
        "python gate_targets.py run --locked {packages} --profile ignite"
    ));
    assert!(!wraps_nextest_run("cargo nextest list {packages} --tests"));
}
