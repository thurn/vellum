//! `ignite test <names>` when a family it needs cannot be listed.

use super::*;

use ignite_core::traits::BuildResult;
use std::fs;

/// A failed build of the product a family's `list` needs leaves that family unlisted, so a word
/// that matches no listed check may still name one of its checks. On 2026-12-01 a compile error
/// in the Rust test build made `ignite test` answer `no check matches <name>` within seconds
/// for every Rust test, by its bare name or its `rust:` path, and the failed build went unseen.
#[test]
fn test_reports_a_failed_listing_build_instead_of_refusing_the_names() {
    let world = jsonl_world();
    let request = |args: &[&str]| Request {
        verb: "test".to_owned(),
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    };
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let reply = verb.run(&world.ctx, &request(&["--all-matches", "it:b"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // The tree changes, so no kept listing serves it, and the product every family's `list`
    // needs no longer builds.
    world
        .git
        .set_object("src", Oid::new("e".repeat(40)).unwrap());
    world.builds.script(
        &TreeId::new("tree-01").unwrap(),
        "deps",
        BuildResult::Failed {
            output: world.dir.join("deps.log"),
            usage: Usage::default(),
        },
    );

    for word in ["unit:a", "b"] {
        let reply = verb.run(&world.ctx, &request(&[word]));
        assert_eq!(reply.exit, Exit::CheckFailed, "{word}: {}", reply.text);
        assert!(
            !reply.text.contains("no check matches"),
            "{word}: {}",
            reply.text
        );
        assert!(
            reply.text.contains("BUILD    deps failed"),
            "{}",
            reply.text
        );
        assert!(
            reply
                .text
                .contains("UNLISTED unit: listing it needs deps, which failed to build"),
            "{}",
            reply.text
        );
        assert!(
            reply
                .text
                .contains(&format!("unknown  {word} matched no listed check")),
            "{}",
            reply.text
        );
    }
}

/// Two `nextest` families in two workspaces and a family whose listing needs a third product,
/// none of them ever listed on this machine.
const THREE_WORKSPACES: &str = r#"
[product.game-tests]
build = "make game"
dir = "game"
inputs = ["crate-closure"]
outputs = ["game/target"]

[product.tool-tests]
build = "make tool"
dir = "tool"
inputs = ["crate-closure"]
outputs = ["tool/target"]

[product.app]
build = "make app"
inputs = ["app"]
outputs = ["out"]

[family.game]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["game-tests"]
list = "cargo nextest list {packages} --message-format json"
run = "cargo nextest run {packages} --message-format libtest-json-plus"
inputs = ["crate-closure"]

[family.tool]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["tool-tests"]
list = "cargo nextest list --workspace --message-format json"
run = "cargo nextest run --workspace --message-format libtest-json-plus"
inputs = ["crate-closure"]

[family.screens]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["app"]
list = "lister"
run = "runner {checks}"
inputs = ["app"]
"#;

/// A tree of [`THREE_WORKSPACES`] whose `core` package defines `a_game_test` and whose `kit`
/// package defines `a_tool_test`, on a machine that has never listed any family, with the verb
/// that tests it.
fn three_workspaces() -> (World, TestVerb) {
    three_workspaces_where_core_needs(&[])
}

/// [`three_workspaces`], with `core` depending by path on the package directories `deps`.
fn three_workspaces_where_core_needs(deps: &[&str]) -> (World, TestVerb) {
    let world = world(THREE_WORKSPACES, &[], FakeHistory::default());
    let package = |name: &str, dir: &str, workspace: &str| ignite_core::inputs::Package {
        name: name.to_owned(),
        dir: dir.to_owned(),
        target_dirs: Vec::new(),
        dep_dirs: if name == "core" {
            deps.iter().map(|d| (*d).to_owned()).collect()
        } else {
            Vec::new()
        },
        runtime_dep_dirs: Vec::new(),
        workspace: workspace.to_owned(),
        root: workspace.to_owned(),
    };
    let files = [
        "game/core/src/lib.rs",
        "tool/kit/src/lib.rs",
        "app/screens.json",
    ];
    let trees = FakeTrees {
        tracked: files.map(str::to_owned).to_vec(),
        graph: CrateGraph {
            packages: vec![
                package("core", "game/core", "game"),
                package("kit", "tool/kit", "tool"),
            ],
            ..CrateGraph::default()
        },
        ..FakeTrees::new(&world.dir, &[])
    };
    let init = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&world.dir)
        .status()
        .unwrap();
    assert!(init.success());
    for file in files {
        fs::create_dir_all(world.dir.join(file).parent().unwrap()).unwrap();
    }
    fs::write(world.dir.join(files[0]), "#[test]\nfn a_game_test() {}\n").unwrap();
    fs::write(world.dir.join(files[1]), "#[test]\nfn a_tool_test() {}\n").unwrap();
    fs::write(world.dir.join(files[2]), "[]\n").unwrap();
    for (path, digit) in [("game/core", "b"), ("tool/kit", "c"), ("app", "d")] {
        world
            .git
            .set_object(path, Oid::new(digit.repeat(40)).unwrap());
    }
    let verb = TestVerb {
        checks: daemon(
            &world,
            ignite_store::local::open_in_memory().unwrap(),
            trees,
        ),
        express: None,
    };
    (world, verb)
}

pub(super) fn test_request(world: &World, words: &[&str]) -> Request {
    Request {
        verb: "test".to_owned(),
        args: words.iter().map(|w| (*w).to_owned()).collect(),
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    }
}

/// When the scheduled family is disabled, its repair command must not build
/// unrelated products to search for the name. Once enabled, even an overdue
/// audit must leave the sweep's verdict available to the author.
#[test]
fn a_scheduled_repair_replays_only_the_named_check_during_audit_debt() {
    let world = jsonl_world();
    let scheduled = r#"
[family.matrix-nightly]
kind = "regression"
adapter = "jsonl"
platforms = "any"
stage = "nightly"
cpu_minutes = 1
family_shares_only = true
native_tier = "scheduled"
schedule_hours = 24
schedule_cloud = true
list = "lister --{stage}"
run = "runner --{stage} {checks}"
inputs = ["src"]
"#;
    tree_manifest::tree_declares(&world, &format!("{MANIFEST}{scheduled}"));
    let check = "matrix-nightly:Example+Card/generated+12:+cast+with+options/engine";
    let other = check.replace("12:", "13:");
    *world.launcher.listing.lock().unwrap() = format!(
        r#"{{"check":"{check}"}}
{{"check":"{other}"}}"#
    );
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let rerun = |name: &str| verb.run(&world.ctx, &test_request(&world, &[name, "--rerun"]));
    let unavailable = rerun(check);
    assert_eq!(unavailable.exit, Exit::Usage, "{}", unavailable.text);
    assert!(
        unavailable
            .text
            .contains("matrix-nightly family is unavailable")
    );
    assert!(world.builds.requests().is_empty());
    assert!(world.launcher.commands("lister").is_empty());

    tree_manifest::overdue_audits(&world);
    world
        .launcher
        .script(check, &[Some("fail"), Some("fail"), Some("pass")]);
    let failed = rerun(check);
    assert_eq!(failed.exit, Exit::CheckFailed, "{}", failed.text);
    assert_eq!(failed.json.unwrap()["failures"][0]["check"], check);

    let reply = rerun(check);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.launcher.commands("lister"),
        [vec!["lister", "--nightly"]]
    );
    assert_eq!(reply.json.unwrap()["outcomes"][0]["check"], check);
    assert!(world.builds.requests().is_empty());

    let absent = check.replace("12:", "14:");
    let reply = rerun(&absent);
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(reply.text.contains(&format!("no check matches {absent}")));
    assert_eq!(
        world.launcher.commands("runner"),
        vec![vec!["runner", "--nightly", check]; 3]
    );
}

/// `ignite test` of one test by its bare name, on a machine that has never listed any family,
/// builds only the products of the family whose packages define the test. In a cloud container
/// on 2026-12-11, `ignite test` of five of Ignite's own tests spent 1,218 s building every
/// family's products to list them (the client's tests, the game's Rust tests and the client)
/// before the tests ran in 2 s.
#[test]
fn a_test_name_builds_only_the_family_whose_packages_define_it() {
    assert_tool_test_discovery("a_tool_test");
}

#[test]
fn a_rust_path_still_builds_the_family_that_defines_it() {
    assert_tool_test_discovery("kit::a_tool_test");
}

fn assert_tool_test_discovery(selector: &str) {
    let (world, verb) = three_workspaces();
    *world.launcher.listing.lock().unwrap() = r#"{"rust-suites": {"kit": {"binary-id": "kit", "binary-name": "kit", "package-name": "kit", "testcases": {"a_tool_test": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#.to_owned();
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"kit::kit$a_tool_test\"}\n".to_owned();

    let reply = verb.run(&world.ctx, &test_request(&world, &[selector]));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let ran = reply.json.as_ref().unwrap()["outcomes"].clone();
    assert_eq!(ran[0]["check"], "tool:kit::a_tool_test", "{}", reply.text);
    let built: Vec<String> = world
        .builds
        .requests()
        .into_iter()
        .map(|(_, product, _)| product)
        .collect();
    assert!(
        built.iter().all(|product| product == "tool-tests"),
        "{built:?}"
    );
    let listed = world.launcher.commands("cargo");
    let listed: Vec<_> = listed.iter().filter(|args| args[2] == "list").collect();
    assert_eq!(
        listed.len(),
        1,
        "only the tool family is listed: {listed:?}"
    );
    assert_eq!(world.launcher.commands("lister").len(), 0);
}

/// A test defined in a package of one workspace is not sought in another workspace whose members
/// depend on that package by path, and that workspace's test build is never asked to select it.
/// A family's crate closure holds such a package, so `ignite test` of a name found in one of the
/// game's card crates asked the client's test build for `-p` that card crate; Cargo refused it
/// as no member of the client's workspace, and the client tests asked for never ran.
#[test]
fn a_test_name_selects_no_package_outside_a_familys_workspace() {
    let (world, verb) = three_workspaces_where_core_needs(&["tool/kit"]);
    *world.launcher.listing.lock().unwrap() = r#"{"rust-suites": {"kit": {"binary-id": "kit", "binary-name": "kit", "package-name": "kit", "testcases": {"a_tool_test": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#.to_owned();
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"kit::kit$a_tool_test\"}\n".to_owned();

    let reply = verb.run(&world.ctx, &test_request(&world, &["a_tool_test"]));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let requests = world.builds.requests();
    assert!(
        requests
            .iter()
            .all(|(_, product, packages)| product == "tool-tests"
                && packages.iter().all(|p| p == "kit")),
        "only the tool workspace builds: {requests:?}"
    );
}

/// A name with a family's prefix that the family lacks is refused without listing another
/// family for it. One `ignite test` with such a name made 50 fresh listings in 2,634 seconds.
#[test]
fn a_missing_prefixed_name_lists_no_unrelated_family() {
    let (world, verb) = three_workspaces();
    *world.launcher.listing.lock().unwrap() = r#"{"rust-suites": {"core": {"binary-id": "core", "binary-name": "core", "package-name": "core", "testcases": {"a_game_test": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#.to_owned();

    let reply = verb.run(
        &world.ctx,
        &test_request(&world, &["a_game_test", "tool:missing_test"]),
    );

    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(
        reply.text.contains("no check matches tool:missing_test"),
        "{}",
        reply.text
    );
    assert_eq!(world.launcher.commands("lister").len(), 0);
    let requests = world.builds.requests();
    assert!(
        requests.iter().all(|(_, product, _)| product != "app"),
        "{requests:?}"
    );
}

/// A bare name that no cheap family holds is still looked for in a family whose listing needs
/// a build, though a prefixed name beside it matches nothing.
#[test]
fn a_bare_new_name_is_found_beside_a_missing_prefixed_name() {
    let (world, verb) = three_workspaces();
    *world.launcher.listing.lock().unwrap() = concat!(
        "{\"check\": \"screens:draws_anew\"}\n",
        r#"{"rust-suites": {"kit": {"binary-id": "kit", "binary-name": "kit", "package-name": "kit", "testcases": {"a_tool_test": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#,
    )
    .to_owned();

    let reply = verb.run(
        &world.ctx,
        &test_request(&world, &["draws_anew", "tool:missing_test"]),
    );

    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(
        reply.text.contains("no check matches tool:missing_test"),
        "{}",
        reply.text
    );
    assert!(!reply.text.contains("draws_anew,"), "{}", reply.text);
    assert_eq!(world.launcher.commands("lister").len(), 1);
}

/// When the build that listing a test's family needs fails, `ignite test` reports it and builds
/// nothing more to look for the name in the families whose listing needs a build of their own.
/// Between 2026-12-09 and 2026-12-11, after a compile error in the game's Rust tests, such runs
/// went on to build the client, its test binaries and the scenario dump, 16,484 CPU-s on two
/// machines, and ran no check.
#[test]
fn a_failed_listing_build_lists_no_family_that_needs_another_build() {
    let (world, verb) = three_workspaces();
    world.builds.script(
        &TreeId::new("tree-01").unwrap(),
        "tool-tests",
        BuildResult::Failed {
            output: world.dir.join("tool.log"),
            usage: Usage::default(),
        },
    );

    let reply = verb.run(&world.ctx, &test_request(&world, &["a_tool_test"]));

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let built: Vec<String> = world
        .builds
        .requests()
        .into_iter()
        .map(|(_, product, _)| product)
        .collect();
    assert_eq!(built, ["tool-tests"], "{}", reply.text);
    assert_eq!(world.launcher.commands("lister").len(), 0);
    for line in [
        "UNLISTED tool: listing it needs tool-tests, which failed to build",
        "unknown  a_tool_test matched no listed check",
        "deferred screens not listed while that build fails; \
         `ignite test screens:a_tool_test` lists it now",
    ] {
        assert!(reply.text.contains(line), "{line}\n{}", reply.text);
    }

    // A word with the family's prefix lists it at once.
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"screens:a_tool_test\"}\n".to_owned();
    let reply = verb.run(&world.ctx, &test_request(&world, &["screens:a_tool_test"]));
    assert_eq!(world.launcher.commands("lister").len(), 1, "{}", reply.text);
}

/// The small family also appears in the names of checks that need a separate build.
fn overlapping_names() -> (World, TestVerb) {
    let world = world(
        r#"
[product.renderer]
build = "make renderer"
inputs = ["src"]
outputs = ["out"]

[family.notes]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister"
run = "runner {checks}"
inputs = ["src"]

[family.layout]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["renderer"]
list_needs = []
list = "lister"
run = "runner {checks}"
inputs = ["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() = concat!(
        "{\"check\":\"notes:read\"}\n",
        "{\"check\":\"layout:notes_read\"}\n",
        "{\"check\":\"layout:notes:other\"}\n",
    )
    .to_owned();
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    (world, verb)
}

#[test]
fn an_unknown_family_prefix_stops_a_mixed_request_before_discovery() {
    let (world, verb) = three_workspaces();
    let reply = verb.run(
        &world.ctx,
        &test_request(&world, &["tool:a_tool_test", "missing:render"]),
    );

    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(
        reply.text.contains("no family is named missing"),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("families: game, screens, tool"),
        "{}",
        reply.text
    );
    assert!(world.builds.requests().is_empty());
    assert!(world.launcher.runs.lock().unwrap().is_empty());
}

#[test]
fn an_unknown_whole_family_stops_a_mixed_request_before_discovery() {
    let manifest = format!(
        r#"{MANIFEST}
[family.rust-format]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister"
run = "runner {{checks}}"
inputs = ["src"]
"#
    );
    let world = world(&manifest, &[], FakeHistory::default());
    // A listing ignores the lines of other families.
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"matrix:cast\"}\n{\"check\":\"sweep:cast\"}\n".to_owned();
    *world.launcher.listing.lock().unwrap() = format!(
        r#"{{"check":"unit:smoke"}}
{{"check":"unit:fmt::read"}}
{{"check":"rust-format:fmt::check"}}
{{"check":"unit:fmt:read"}}
{NEXTEST_LISTING}"#
    );
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let test = |words: &[&str]| verb.run(&world.ctx, &test_request(&world, words));

    let typo = test(&["unit:smoke", "fmt:"]);
    assert_eq!(typo.exit, Exit::Usage, "{}", typo.text);
    assert!(typo.text.contains("Unknown family `fmt`"), "{}", typo.text);
    assert!(typo.text.contains("rust-format:"), "{}", typo.text);
    assert!(typo.text.contains("--all-matches fmt:"), "{}", typo.text);
    assert!(world.builds.requests().is_empty());
    assert!(world.launcher.runs.lock().unwrap().is_empty());

    let fixed = test(&["unit:smoke", "rust-format:"]);
    assert_eq!(fixed.exit, Exit::Success, "{}", fixed.text);
    assert_eq!(fixed.json.unwrap()["outcomes"].as_array().unwrap().len(), 2);
    assert_eq!(world.launcher.commands("lister").len(), 2);
    assert!(world.launcher.commands("cargo").is_empty());

    for (words, count) in [
        (&["--all-matches", "fmt:"][..], 3),
        (&["--all-matches", "fmt:read"][..], 1),
        (&["fmt::"][..], 2),
        (&["*fmt::*"][..], 2),
    ] {
        let reply = test(words);
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(
            reply.json.unwrap()["outcomes"].as_array().unwrap().len(),
            count
        );
    }
}

#[test]
fn a_whole_family_name_avoids_unrelated_builds_and_explains_known_matches() {
    let (world, verb) = overlapping_names();
    let scoped = test_request(&world, &["notes"]);
    let first = verb.run(&world.ctx, &scoped);
    assert_eq!(first.exit, Exit::Success, "{}", first.text);
    assert!(first.text.contains("ignite test notes:"), "{}", first.text);
    assert!(first.text.contains("--all-matches notes"));
    assert_eq!(world.launcher.commands("lister").len(), 1);
    assert!(world.builds.requests().is_empty());
    let broad = verb.run(
        &world.ctx,
        &test_request(&world, &["--all-matches", "notes"]),
    );
    assert_eq!(broad.exit, Exit::Success, "{}", broad.text);
    assert_eq!(broad.json.unwrap()["outcomes"].as_array().unwrap().len(), 3);
    let before = world.builds.requests().len();
    assert!(before > 0);
    let narrow = verb.run(&world.ctx, &scoped);
    assert_eq!(narrow.exit, Exit::Success, "{}", narrow.text);
    assert!(
        narrow.text.contains("layout") && narrow.text.contains("renderer"),
        "{}",
        narrow.text
    );
    assert_eq!(
        narrow.json.unwrap()["outcomes"].as_array().unwrap().len(),
        1
    );
    assert_eq!(world.builds.requests().len(), before);
}

#[test]
fn a_substring_still_selects_multiple_families_and_names_their_products() {
    let (world, verb) = overlapping_names();
    let reply = verb.run(&world.ctx, &test_request(&world, &["read"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["outcomes"].as_array().unwrap().len(), 2);
    assert!(
        reply.text.contains("layout, notes") && reply.text.contains("renderer"),
        "{}",
        reply.text
    );
    assert!(!reply.text.contains("--all-matches"));
}

#[test]
fn another_word_does_not_turn_a_family_name_back_into_a_substring() {
    let (world, verb) = overlapping_names();
    let reply = verb.run(
        &world.ctx,
        &test_request(&world, &["notes", "layout:notes_read"]),
    );
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["outcomes"].as_array().unwrap().len(), 2);
}

pub(super) fn grouped() -> (World, TestVerb) {
    let world = world(
        r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
inputs = ["src"]
digest_inputs = ["src"]
list = "lister"
run = "runner {checks}"
list_groups = ["groups", '{"groups":["red","red-fox","blue","Mana+Tithe"],"reserved":["fixtures"]}']
"#,
        &[],
        FakeHistory::default(),
    );
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    (world, verb)
}

#[test]
fn a_group_boundary_preserves_globs_and_deduplicates_the_requested_groups() {
    let (world, verb) = grouped();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a","digest":"1"}
{"check":"unit:red/play/b","digest":"2"}
{"check":"unit:blue/play/a","digest":"3"}"#
        .into();
    let request = test_request(&world, &["unit:blue", "unit:red/*/a", "unit:red/play/a"]);
    let reply = verb.run(&world.ctx, &request);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.launcher.commands("lister")[0],
        ["lister", "red", "blue"]
    );
    assert_eq!(reply.json.unwrap()["outcomes"].as_array().unwrap().len(), 2);
    assert!(world.checks.latest_listing("unit").is_none());
    assert!(world.hub.listing_keys().is_empty());
    let again = verb.run(&world.ctx, &request);
    assert_eq!(again.json.unwrap()["from_cache"], 2);
    assert_eq!(world.launcher.commands("groups").len(), 1);
    assert_eq!(world.launcher.commands("lister").len(), 1);
}

#[test]
fn a_group_with_capitals_and_a_plus_is_listed_alone() {
    let (world, verb) = grouped();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:Mana+Tithe/play/a"}"#.into();
    let reply = verb.run(&world.ctx, &test_request(&world, &["unit:Mana+Tithe/"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.launcher.commands("lister")[0],
        ["lister", "Mana+Tithe"]
    );
    assert_eq!(reply.json.unwrap()["outcomes"].as_array().unwrap().len(), 1);
}

#[test]
fn broad_or_ambiguous_words_keep_all_matches_and_unknown_names_still_fail() {
    for (words, count) in [
        (vec!["unit:red"], 2),
        (vec!["unit:re"], 2),
        (vec!["unit:r*"], 2),
        (vec!["unit:Mana*"], 1),
        (vec!["unit:red/", "play"], 3),
        (vec!["unit:fixtures/"], 1),
        (vec!["unit:blue", "unit:"], 5),
        (vec!["unit:blue", "unit:red"], 3),
        (vec!["unit:missing/"], 0),
        (vec!["unit:Blue"], 0),
    ] {
        let (world, verb) = grouped();
        *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a"}
{"check":"unit:red-fox/play/b"}
{"check":"unit:blue/play/c"}
{"check":"unit:fixtures/example/a"}
{"check":"unit:Mana+Tithe/example/d"}"#
            .into();
        let reply = verb.run(&world.ctx, &test_request(&world, &words));
        assert_eq!(
            world.launcher.commands("lister")[0],
            ["lister"],
            "{words:?}"
        );
        if count == 0 {
            assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
            assert!(reply.text.contains("no check matches"));
        } else {
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert_eq!(
                reply.json.unwrap()["outcomes"].as_array().unwrap().len(),
                count,
                "{words:?}"
            );
        }
    }
}

#[test]
fn a_panicking_play_still_fails_and_can_be_rerun_by_name() {
    let (world, verb) = grouped();
    let check = "unit:red/panic/a";
    *world.launcher.listing.lock().unwrap() = format!(r#"{{"check":"{check}","digest":"panic"}}"#);
    world
        .launcher
        .script(check, &[Some("fail"), Some("fail"), Some("pass")]);
    let ask = |words: &[&str]| verb.run(&world.ctx, &test_request(&world, words));
    let failed = ask(&[check]);
    assert_eq!(failed.exit, Exit::CheckFailed, "{}", failed.text);
    assert!(failed.text.contains(check));
    let cached = ask(&[check]);
    assert_eq!(cached.exit, Exit::CheckFailed);
    assert!(
        cached
            .text
            .contains(&format!("ignite test --rerun {check}"))
    );
    let rerun = ask(&["--rerun", check]);
    assert_eq!(rerun.exit, Exit::Success, "{}", rerun.text);
    assert_eq!(world.launcher.commands("runner").len(), 3);
    assert_eq!(world.launcher.commands("lister"), [vec!["lister", "red"]]);
}

/// A bare word that matches checks in two families builds both families' products. The reply
/// names each family's checks alone, so the next run can build only the products it needs; a
/// word that matches one family gets no such line.
#[test]
fn a_bare_word_matching_two_families_names_each_family_alone() {
    let world = jsonl_world();
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let request = |args: &[&str]| Request {
        verb: "test".to_owned(),
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    };

    // `a` is in `unit:a` and in the Rust test `rs:core::a`.
    let both = verb.run(&world.ctx, &request(&["a"]));
    assert!(
        both.text.contains(
            "narrow   Each family alone builds only its own products: \
             `ignite test rs:*a*` (deps), `ignite test unit:*a*` (deps)."
        ),
        "{}",
        both.text
    );

    // The suggested selector runs that family's match alone: `unit:a`, not `rs:core::a`.
    let narrowed = verb.run(&world.ctx, &request(&["unit:*a*"]));
    assert!(
        narrowed.text.contains("ran      1 checks"),
        "{}",
        narrowed.text
    );
    assert!(!narrowed.text.contains("narrow "), "{}", narrowed.text);

    // `b` is only in `unit:b`.
    let one = verb.run(&world.ctx, &request(&["b"]));
    assert!(one.text.contains("matched "), "{}", one.text);
    assert!(!one.text.contains("narrow "), "{}", one.text);
}

/// A sweep family that lists some of another family's checks runs the same tests, so a bare
/// name runs each once. Naming the sweep still runs its check, to reproduce its failure.
#[test]
fn a_bare_name_runs_a_repeated_check_once() {
    let family = |name: &str, more: &str| {
        format!(
            "[family.{name}]\n{more}kind = \"regression\"\nadapter = \"jsonl\"\n\
             platforms = \"any\"\nlist = \"lister\"\n\
             run = \"runner {{checks}}\"\ninputs = [\"src\"]\n"
        )
    };
    let manifest = family("matrix", "") + &family("sweep", "repeats = \"matrix\"\n");
    let world = world(&manifest, &[], FakeHistory::default());
    // A listing ignores the lines of other families.
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"matrix:cast\"}\n{\"check\":\"sweep:cast\"}\n".to_owned();
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let ran = |name: &str| {
        let reply = verb.run(&world.ctx, &test_request(&world, &[name, "--rerun"]));
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        reply.text
    };
    let bare = ran("cast");
    assert!(bare.contains("Left out 1 sweep checks"), "{bare}");
    assert!(bare.contains("ran      1 checks"), "{bare}");
    let named = ran("sweep:cast");
    assert!(named.contains("ran      1 checks"), "{named}");
    assert_eq!(
        world.launcher.commands("runner"),
        [vec!["runner", "matrix:cast"], vec!["runner", "sweep:cast"]]
    );
}
