//! `ignite test <family>:*<name>*` builds and lists only the packages that could hold the name.
//! It used to list every package that had changed since the family's newest listing, which after
//! a tree moved to a newer base compiled the test programs of the whole workspace.

use super::named::test_request;
use super::package_listings::{
    PACKAGES, both_packages, gate_listing, list_commands, workspace_trees, workspace_world,
    workspace_world_in, write_workspace,
};
use super::*;
use crate::checks::verbs::TestVerb;

/// A listing of the `cards` package's one test, `cards::exiles_it`.
const CARDS_TEST: &str = r#"{"rust-suites": {"cards": {"binary-id": "cards", "binary-name": "cards", "package-name": "cards", "testcases": {"exiles_it": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#;
const CORE: &str = "game/core/src/lib.rs";
const CARDS_V2: &str = "#[test]\nfn exiles_it() {}\n";

/// The workspace in a git checkout, with a test in each package.
fn tested_world() -> (World, Arc<Checks>) {
    let (world, checks) = workspace_world();
    init_git(&world);
    (world, checks)
}

/// [`tested_world`] in a repository whose one Cargo workspace has its home at the checkout's
/// root and holds the packages of several products: `cards` and `core` under `game`, where the
/// product of the `rs` family is built, and `ui` under `app`.
fn shared_workspace_world() -> (World, Arc<Checks>) {
    let manifest = PACKAGES.replace("[product.deps]\n", "[product.deps]\ndir = \"game\"\n");
    let (world, checks) = workspace_world_in(&manifest, |graph| {
        let mut ui = graph.packages[0].clone();
        ui.name = "ui".to_owned();
        ui.dir = "app/ui".to_owned();
        graph.packages.push(ui);
        for package in &mut graph.packages {
            package.workspace = String::new();
            package.root = String::new();
        }
    });
    init_git(&world);
    (world, checks)
}

fn init_git(world: &World) {
    let init = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&world.dir)
        .status()
        .unwrap();
    assert!(init.success());
}

/// Changes both packages since the newest listing, if there is one.
fn change_both(world: &World, core: &str) {
    write_workspace(world, CARDS_V2, 'd');
    fs::write(world.dir.join(CORE), core).unwrap();
    for path in [CORE, "game/core"] {
        world
            .git
            .set_object(path, Oid::new("e".repeat(40)).unwrap());
    }
    // The gate also lists the `unit` family.
    *world.launcher.listing.lock().unwrap() = format!("{{\"check\": \"unit:a\"}}\n{CARDS_TEST}\n");
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"cards::cards$exiles_it\"}\n".to_owned();
}

/// The packages that `ignite test <wanted>` asks builds for, one entry a build.
fn built_for(world: &World, checks: &Arc<Checks>, wanted: &str) -> Vec<Vec<String>> {
    let before = world.builds.requests().len();
    let verb = TestVerb {
        checks: Arc::clone(checks),
        express: None,
    };
    let request = Request {
        verb: "test".to_owned(),
        args: vec![wanted.to_owned()],
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    };
    let reply = verb.run(&world.ctx, &request);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let ran = reply.json.as_ref().unwrap()["outcomes"].clone();
    assert_eq!(ran[0]["check"], "rs:cards::exiles_it", "{}", reply.text);
    let requests = world.builds.requests().split_off(before);
    requests.into_iter().map(|(_, _, p)| p).collect()
}

fn assert_only_cards(built: &[Vec<String>]) {
    assert!(!built.is_empty());
    assert!(built.iter().all(|p| *p == ["cards"]), "{built:?}");
}

#[test]
fn a_prefixed_name_builds_only_the_package_that_defines_it() {
    for word in [
        "rs:*exiles_it*",
        "rs:cards::exiles_it",
        "rs:*cards::exiles*",
    ] {
        let (world, checks) = tested_world();
        gate_listing(&world, &checks);
        change_both(&world, "// exiles_it\n#[test]\nfn a() {}\n");
        assert_only_cards(&built_for(&world, &checks, word));
    }
}

#[test]
fn a_bare_name_relists_its_new_test_without_building_an_edited_dependency_test() {
    for (word, listing_packages) in [
        ("exiles_it", vec!["cards"]),
        ("*exiles_it*", vec!["cards", "core"]),
    ] {
        let (world, _) = tested_world();
        let mut trees = workspace_trees(&world, &[]);
        trees.changed = vec![CORE.into(), "game/cards/src/lib.rs".into()];
        let checks = daemon(
            &world,
            ignite_store::local::open_in_memory().unwrap(),
            trees,
        );
        *world.launcher.listing.lock().unwrap() =
            both_packages().replace("\"b\":", "\"exiles_it_old\":");
        gate_listing(&world, &checks);
        let before = list_commands(&world).len();
        change_both(&world, "// exiles_it\n#[test]\nfn a() {}\n");

        let built = built_for(&world, &checks, word);
        assert_eq!(built[0], listing_packages, "{word}: {built:?}");
        let lists = list_commands(&world);
        let list = lists[before..]
            .iter()
            .find(|args| args[0] == "cargo")
            .unwrap();
        let packages: Vec<_> = list
            .windows(2)
            .filter(|pair| pair[0] == "-p")
            .map(|pair| pair[1].as_str())
            .collect();
        assert_eq!(packages, listing_packages);
    }
}

/// A glob used to build every package the branch changes beside the known matches, even one
/// that nowhere mentions the name. A changed package that gained a matching test is still built,
/// and its test is found.
#[test]
fn a_glob_builds_a_changed_package_only_when_it_could_hold_a_match() {
    for (core, expected) in [
        ("#[test]\nfn a() {}\n", vec!["cards"]),
        ("#[test]\nfn exiles_it_too() {}\n", vec!["cards", "core"]),
    ] {
        let (world, _) = tested_world();
        let mut trees = workspace_trees(&world, &[]);
        trees.changed = vec![CORE.into(), "game/cards/src/lib.rs".into()];
        let checks = daemon(
            &world,
            ignite_store::local::open_in_memory().unwrap(),
            trees,
        );
        *world.launcher.listing.lock().unwrap() =
            both_packages().replace("\"b\":", "\"exiles_it\":");
        gate_listing(&world, &checks);
        change_both(&world, core);

        let built = built_for(&world, &checks, "*exiles_it*");
        assert_eq!(built[0], expected, "{core}: {built:?}");
    }
}

/// A finished landing waits for a request to verify a staging failure, so what its worker runs
/// is built and tested in the class of a landing. Any other ticket's run is an agent's.
#[test]
fn a_staging_verification_runs_in_the_class_of_a_landing() {
    for (verifies, class) in [(true, Class::Land), (false, Class::Agent)] {
        let (world, checks) = tested_world();
        change_both(&world, "#[test]\nfn a() {}\n");
        checks
            .cache
            .conn()
            .execute(
                "INSERT INTO trees (id, path, kind, state, verifies_staging)
                 VALUES ('tree-01', '/tree-01', 'ticket', 'leased', ?1)",
                [verifies],
            )
            .unwrap();
        built_for(&world, &checks, "rs:cards::exiles_it");
        let built = world.builds.requests_for();
        assert!(!built.is_empty());
        assert!(built.iter().all(|(_, who)| who.class == class), "{built:?}");
        let records = world.hub.stored_records();
        let test = records.iter().find(|r| r.verb == "test").unwrap();
        assert_eq!(test.class, class);
    }
}

/// A new cloud container holds no listing to compare with.
#[test]
fn a_prefixed_name_on_a_machine_with_no_listing_builds_only_its_package() {
    let (world, checks) = tested_world();
    change_both(&world, "#[test]\nfn a() {}\n");
    assert_only_cards(&built_for(&world, &checks, "rs:*exiles_it*"));
}

/// The listing for the named packages lacks the others' tests, so it never replaces the
/// family's listing.
#[test]
fn a_listing_for_a_name_is_not_kept_as_the_familys() {
    let (world, checks) = tested_world();
    gate_listing(&world, &checks);
    change_both(&world, "#[test]\nfn a() {}\n");
    built_for(&world, &checks, "rs:*exiles_it*");
    let listed = list_commands(&world).len();
    gate_listing(&world, &checks);
    let lists = list_commands(&world);
    let last = lists[listed..].iter().find(|a| a[0] == "cargo").unwrap();
    assert!(last.contains(&"core".to_owned()), "{last:?}");
}

/// A macro can make the name of a test from its arguments, so any mention of the name in a
/// package with such a macro counts.
#[test]
fn a_package_whose_macros_name_tests_is_listed_for_a_name_it_mentions() {
    let (world, checks) = tested_world();
    gate_listing(&world, &checks);
    change_both(
        &world,
        "macro_rules! t { ($n:ident) => { #[test]\nfn $n() {} } }\nt!(exiles_it);\n",
    );
    let built = built_for(&world, &checks, "rs:*exiles_it*");
    assert!(
        built.iter().any(|p| p.contains(&"core".to_owned())),
        "{built:?}"
    );
}

/// The directory of the family's product, not the workspace's home, says which packages the
/// family lists. Comparing the workspace found none, so each name listed the family whole.
#[test]
fn a_name_builds_only_its_package_where_products_share_a_workspace() {
    for listed in [true, false] {
        for word in ["rs:*exiles_it*", "rs:cards::exiles_it", "exiles_it"] {
            let (world, checks) = shared_workspace_world();
            if listed {
                gate_listing(&world, &checks);
            }
            change_both(&world, "#[test]\nfn a() {}\n");
            assert_only_cards(&built_for(&world, &checks, word));
        }
    }
}

/// A cloud container never has a listing of the whole family, so a package whose macros name
/// tests must not be built there for every name.
#[test]
fn a_package_whose_macros_name_other_tests_is_not_listed() {
    let (world, checks) = tested_world();
    change_both(
        &world,
        "macro_rules! t { ($n:ident) => { #[test]\nfn $n() {} } }\nt!(draws_it);\n",
    );
    assert_only_cards(&built_for(&world, &checks, "rs:*exiles_it*"));
}

/// Only a file with tests can put a name into a test's, so a function or module of the library
/// that has the name selects nothing.
#[test]
fn a_library_function_with_the_name_does_not_select_its_package() {
    let (world, checks) = tested_world();
    change_both(&world, "#[test]\nfn a() {}\n");
    let library = "game/core/src/exiles_it.rs";
    fs::write(world.dir.join(library), "pub fn exiles_it() {}\n").unwrap();
    let manifest = "[package]\nname = \"core\"\n[dependencies]\nexiles_it = \"1\"\n";
    fs::write(world.dir.join("game/core/Cargo.toml"), manifest).unwrap();
    assert_only_cards(&built_for(&world, &checks, "rs:*exiles_it*"));
}

/// When no file with tests fits the name, the packages with tests that mention it are listed.
#[test]
fn a_name_no_test_file_defines_is_looked_for_where_it_is_mentioned() {
    let (world, checks) = tested_world();
    change_both(&world, "#[test]\nfn a() {}\n");
    let cards =
        "macro_rules! made { () => { concat!(\"exiles\", \"_it\") } }\n#[test]\nfn b() {}\n";
    fs::write(world.dir.join("game/cards/src/lib.rs"), cards).unwrap();
    fs::write(world.dir.join("game/cards/src/it.rs"), "// exiles_it\n").unwrap();
    assert_only_cards(&built_for(&world, &checks, "rs:*exiles_it*"));
}

/// The names a macro makes are in the files that call it, wherever in the package they are.
#[test]
fn a_package_that_calls_a_test_macro_in_another_file_is_listed() {
    let (world, checks) = tested_world();
    change_both(
        &world,
        "macro_rules! t { ($n:ident) => { #[test]\nfn $n() {} } }\nmod more;\n",
    );
    fs::write(world.dir.join("game/core/src/more.rs"), "t!(exiles_it);\n").unwrap();
    let built = built_for(&world, &checks, "rs:*exiles_it*");
    let both = ["cards".to_owned(), "core".to_owned()];
    assert!(built.iter().any(|p| *p == both), "{built:?}");
}

/// The names a macro makes can come from a list that another package's macro passes to it.
#[test]
fn a_package_that_takes_test_names_from_another_packages_list_is_listed() {
    let (world, checks) = tested_world();
    change_both(
        &world,
        "macro_rules! t { ($n:ident) => { #[test]\nfn $n() {} } }\ncards::list!(t);\n",
    );
    let built = built_for(&world, &checks, "rs:*exiles_it*");
    let both = ["cards".to_owned(), "core".to_owned()];
    assert!(built.iter().any(|p| *p == both), "{built:?}");
}

/// A package that compiles another package's test file has that file's tests too.
#[test]
fn a_package_that_compiles_the_file_by_path_is_listed_as_well() {
    let (world, checks) = tested_world();
    change_both(
        &world,
        "#[path = \"../../cards/src/lib.rs\"]\nmod shared;\n#[test]\nfn a() {}\n",
    );
    let built = built_for(&world, &checks, "rs:*exiles_it*");
    let both = ["cards".to_owned(), "core".to_owned()];
    assert!(built.iter().any(|p| *p == both), "{built:?}");
}

/// The family's name alone, or a glob of everything, still asks for the whole family.
#[test]
fn a_whole_family_is_still_listed_whole() {
    for word in ["rs:", "rs:*"] {
        let (world, checks) = tested_world();
        change_both(&world, "#[test]\nfn a() {}\n");
        let built = built_for(&world, &checks, word);
        assert!(built.contains(&Vec::new()), "{word}: {built:?}");
    }
}

/// What one name's listing found of a package answers the next name, though that listing is
/// not kept: the second request builds nothing of `cards` to list it again. An edit to `core`,
/// which `cards` depends on, still builds both packages' tests to run them.
#[test]
fn a_second_name_lists_only_the_packages_the_first_did_not() {
    let (world, checks) = tested_world();
    gate_listing(&world, &checks);
    change_both(&world, "#[test]\nfn exiles_it_more() {}\n");
    built_for(&world, &checks, "rs:cards::exiles_it");
    // A listing that holds no test of `cards`: its test can only come from the first one.
    *world.launcher.listing.lock().unwrap() = listing_of("core", "exiles_it_more");
    let passes = |tests: &[(&str, &str)]| {
        let lines = tests.iter().map(|(p, t)| {
            format!("{{\"type\":\"test\",\"event\":\"ok\",\"name\":\"{p}::{p}${t}\"}}\n")
        });
        *world.launcher.nextest_run.lock().unwrap() = lines.collect();
    };
    passes(&[("cards", "exiles_it"), ("core", "exiles_it_more")]);
    let listed = list_commands(&world).len();
    built_for(&world, &checks, "rs:*exiles_it*");
    assert_eq!(listed_packages(&world, listed), [["core"]]);

    fs::write(world.dir.join(CORE), "#[test]\nfn exiles_it_too() {}\n").unwrap();
    for path in [CORE, "game/core"] {
        let changed = Oid::new("f".repeat(40)).unwrap();
        world.git.set_object(path, changed);
    }
    *world.launcher.listing.lock().unwrap() = listing_of("core", "exiles_it_too");
    passes(&[("cards", "exiles_it"), ("core", "exiles_it_too")]);
    let listed = list_commands(&world).len();
    let built = built_for(&world, &checks, "rs:*exiles_it*");
    assert_eq!(listed_packages(&world, listed), [["core"]]);
    assert!(
        built.contains(&vec!["cards".to_owned(), "core".to_owned()]),
        "{built:?}"
    );
}

/// A nextest listing of one test of `package`.
fn listing_of(package: &str, test: &str) -> String {
    CARDS_TEST
        .replace("cards", package)
        .replace("exiles_it", test)
        + "\n"
}

/// The packages named by each listing command after the first `skip` commands.
fn listed_packages(world: &World, skip: usize) -> Vec<Vec<String>> {
    list_commands(world)[skip..]
        .iter()
        .filter(|args| args[0] == "cargo")
        .map(|args| {
            args.windows(2)
                .filter(|pair| pair[0] == "-p")
                .map(|pair| pair[1].clone())
                .collect()
        })
        .collect()
}

/// On a fresh cloud container with no local `latest_listing`, running a named `nextest` check
/// (such as an `on_base` comparison or `replay`) parses the package from `<family>:<package>::`
/// instead of building and listing the whole workspace.
#[test]
fn run_checks_scopes_nextest_package_without_latest_listing() {
    use crate::land::env::{ChecksGate, GateTree, LandGate as _};

    let (world, checks) = tested_world();
    assert!(checks.latest_listing("rs").is_none());
    *world.launcher.listing.lock().unwrap() = format!("{CARDS_TEST}\n");
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"cards::cards$exiles_it\"}\n".to_owned();
    let check = CheckName::new("rs:cards::exiles_it").unwrap();
    let gate_tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let gate = ChecksGate { checks };
    let before = world.builds.requests().len();
    let listed = list_commands(&world).len();

    let verdicts = gate.run_checks(&world.ctx, &gate_tree, &[check], &options(false));
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0].outcome, Outcome::Pass, "{verdicts:?}");
    let built: Vec<_> = world.builds.requests()[before..]
        .iter()
        .filter(|(_, product, _)| product == "deps")
        .map(|(_, _, packages)| packages.clone())
        .collect();
    assert_only_cards(&built);
    assert_eq!(listed_packages(&world, listed), [["cards"]]);
}

/// A newly added `nextest` test that is absent from `latest_listing` still scopes to its own
/// package instead of falling back to a whole-workspace build.
#[test]
fn run_checks_scopes_new_nextest_check_missing_from_latest_listing() {
    use crate::land::env::{ChecksGate, GateTree, LandGate as _};

    let (world, checks) = tested_world();
    *world.launcher.listing.lock().unwrap() =
        format!("{{\"check\": \"unit:a\"}}\n{}", both_packages());
    gate_listing(&world, &checks);
    assert!(checks.latest_listing("rs").is_some());
    change_both(&world, "// touched\n#[test]\nfn a() {}\n");
    let check = CheckName::new("rs:cards::exiles_it").unwrap();
    let gate_tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let gate = ChecksGate { checks };
    let before = world.builds.requests().len();
    let listed = list_commands(&world).len();

    let verdicts = gate.run_checks(&world.ctx, &gate_tree, &[check], &options(false));
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0].outcome, Outcome::Pass, "{verdicts:?}");
    let built: Vec<_> = world.builds.requests()[before..]
        .iter()
        .filter(|(_, product, _)| product == "deps")
        .map(|(_, _, packages)| packages.clone())
        .collect();
    assert_only_cards(&built);
    assert_eq!(listed_packages(&world, listed), [["cards"]]);
}

/// A landing gate repairing an open regression in a `nextest` family builds only the edited and
/// regressed packages instead of the whole workspace.
#[test]
fn repair_gate_scopes_nextest_build_to_regressed_and_edited_packages() {
    let (mut world, _) = shared_workspace_world();
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.threshold = 0.0;
    let ticket: ignite_core::ids::TicketId = "tk.7".parse().unwrap();
    world
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            check: CheckName::new("rs:cards::exiles_it").unwrap(),
            ticket: ticket.clone(),
            off: false,
            retiring: false,
        }]);
    let mut trees = workspace_trees(&world, &[]);
    trees.changed = vec!["game/cards/src/lib.rs".into()];
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        trees,
    );
    *world.launcher.listing.lock().unwrap() = format!("{{\"check\": \"unit:a\"}}\n{CARDS_TEST}\n");
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"cards::cards$exiles_it\"}\n".to_owned();
    let mut opts = options(false);
    opts.verb = "land".to_owned();
    opts.class = Class::Land;
    opts.stage = RunStage::Gate;
    opts.ticket = Some(ticket);
    let tree = TreeId::new("tree-01").unwrap();
    let before = world.builds.requests().len();

    let gated = checks.gate(&world.ctx, &tree, &opts);
    assert!(gated.run.passed(), "{gated:?}");
    let built: Vec<_> = world.builds.requests()[before..]
        .iter()
        .filter(|(_, product, _)| product == "deps")
        .map(|(_, _, packages)| packages.clone())
        .collect();
    assert_only_cards(&built);
}

/// [`PACKAGES`] with a family whose listing needs a product build of its own.
fn costly_family_world() -> (World, TestVerb) {
    let manifest = format!(
        r#"{PACKAGES}
[product.app]
build = "make app"
inputs = ["game"]
outputs = ["app-out"]

[family.screens]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["app"]
list = "lister"
run = "runner {{checks}}"
inputs = ["game"]
"#
    );
    let (world, checks) = workspace_world_in(&manifest, |_| {});
    init_git(&world);
    change_both(&world, "#[test]\nfn a() {}\n");
    let verb = TestVerb {
        checks,
        express: None,
    };
    (world, verb)
}

#[test]
fn a_missing_prefixed_name_on_a_cold_tree_builds_nothing_for_other_families() {
    let (world, verb) = costly_family_world();

    let reply = verb.run(
        &world.ctx,
        &test_request(&world, &["exiles_it", "rs:no_such_test"]),
    );

    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(
        reply.text.contains("no check matches rs:no_such_test"),
        "{}",
        reply.text
    );
    let requests = world.builds.requests();
    assert!(
        requests.iter().all(|(_, product, _)| product != "app"),
        "{requests:?}"
    );
}

/// A name that no package of the family could hold is refused before anything is listed: listing
/// the family whole to find that out built every test program.
#[test]
fn a_prefixed_name_no_package_holds_builds_nothing() {
    // A test of another workspace, and a package that does not exist.
    for word in ["rs:*no_such_test*", "rs:absent_tests::all::*"] {
        let (world, checks) = tested_world();
        gate_listing(&world, &checks);
        change_both(&world, "#[test]\nfn a() {}\n");
        let built = world.builds.requests().len();
        let listed = list_commands(&world).len();
        let verb = TestVerb {
            checks,
            express: None,
        };
        let reply = verb.run(&world.ctx, &test_request(&world, &[word]));
        assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
        assert!(
            reply.text.contains(&format!("no check matches {word}")),
            "{}",
            reply.text
        );
        assert_eq!(world.builds.requests().len(), built);
        assert_eq!(list_commands(&world).len(), listed);
    }
}

/// A word for another family's check, such as the path of a Python test, used to be read as a
/// Rust test name. Its `/` or `.` is in no identifier, so nothing was narrowed, and a run that
/// named tests needing no cards built every changed package.
#[test]
fn another_familys_name_or_path_does_not_widen_a_prefixed_name() {
    for other in ["unit", "tools/a.py"] {
        let (world, checks) = tested_world();
        gate_listing(&world, &checks);
        change_both(&world, "#[test]\nfn unit() {}\n");
        *world.launcher.listing.lock().unwrap() =
            format!("{{\"check\": \"unit:tools/a.py\"}}\n{CARDS_TEST}\n");
        let before = list_commands(&world).len();
        let verb = TestVerb {
            checks: Arc::clone(&checks),
            express: None,
        };
        let request = test_request(&world, &["rs:cards::exiles_it", other]);
        let reply = verb.run(&world.ctx, &request);

        let lists = list_commands(&world);
        let listed: Vec<_> = lists[before..]
            .iter()
            .filter(|args| args[0] == "cargo")
            .flat_map(|args| args.windows(2).filter(|pair| pair[0] == "-p"))
            .map(|pair| pair[1].clone())
            .collect();
        assert_eq!(listed, ["cards"], "{other}: {}", reply.text);
    }
}

/// A Python test file's path used to be looked for in every family: on a machine with no
/// listings, the family that holds it waits for a product build, so it was listed only in the
/// round that builds every such family.
#[test]
fn a_path_a_family_names_lists_that_family_alone() {
    let manifest = format!(
        r#"{PACKAGES}
[product.app]
build = "make app"
inputs = ["game"]
outputs = ["app-out"]

[family.screens]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["app"]
list = "lister screens"
run = "runner {{checks}}"
inputs = ["game"]

[family.python]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["app"]
list = "lister python"
run = "runner {{checks}}"
inputs = ["game"]
names_files = ["tools/tests/**/*.py"]
"#
    );
    for word in ["tools/tests/test_a.py", "tools/tests/test_a.py::t"] {
        let (world, checks) = workspace_world_in(&manifest, |_| {});
        init_git(&world);
        fs::create_dir_all(world.dir.join("tools/tests")).unwrap();
        fs::write(world.dir.join("tools/tests/test_a.py"), "def t(): pass\n").unwrap();
        *world.launcher.listing.lock().unwrap() =
            "{\"check\": \"python:tools/tests/test_a.py::t\"}\n".to_owned();
        let verb = TestVerb {
            checks,
            express: None,
        };

        let reply = verb.run(&world.ctx, &test_request(&world, &[word]));

        assert_eq!(
            list_commands(&world),
            [["lister", "python"]],
            "{word}: {}",
            reply.text
        );
    }
}

#[test]
fn a_word_without_the_text_a_familys_names_hold_does_not_list_it() {
    let manifest = format!(
        r#"{PACKAGES}
[product.app]
build = "make app"
inputs = ["game"]
outputs = ["app-out"]

[family.prompts]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["app"]
list = "lister prompts"
run = "runner {{checks}}"
inputs = ["game"]
names_hold = "completion"

[family.cards]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = []
list = "lister cards"
run = "runner {{checks}}"
inputs = ["game"]
"#
    );
    // Neither word matches a listed check, so every family that could hold it is listed.
    for (word, listed) in [
        ("eye_of_doom", &[["lister", "cards"]][..]),
        (
            "completion/eye_of_doom",
            &[["lister", "cards"], ["lister", "prompts"]][..],
        ),
    ] {
        let (world, checks) = workspace_world_in(&manifest, |_| {});
        init_git(&world);
        *world.launcher.listing.lock().unwrap() = format!("{{\"check\": \"cards:{word}\"}}\n");
        let verb = TestVerb {
            checks,
            express: None,
        };

        let reply = verb.run(&world.ctx, &test_request(&world, &[word]));

        let mut commands = list_commands(&world);
        // `PACKAGES` declares families of its own, which other commands list.
        commands.retain(|command| command[0] == "lister" && command.len() > 1);
        commands.sort();
        assert_eq!(commands, listed, "{word}: {}", reply.text);
    }
}
