//! `ignite test <family>:*<name>*` builds and lists only the packages that could hold the name.
//! It used to list every package that had changed since the family's newest listing, which after
//! a tree moved to a newer base compiled the test programs of the whole workspace.

use super::package_listings::{gate_listing, list_commands, workspace_world, write_workspace};
use super::*;
use crate::checks::verbs::TestVerb;

/// A listing of the `cards` package's one test, `cards::exiles_it`.
const CARDS_TEST: &str = r#"{"rust-suites": {"cards": {"binary-id": "cards", "binary-name": "cards", "package-name": "cards", "testcases": {"exiles_it": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#;
const CORE: &str = "game/core/src/lib.rs";
const CARDS_V2: &str = "#[test]\nfn exiles_it() {}\n";

/// The workspace in a git checkout, with a test in each package.
fn tested_world() -> (World, Arc<Checks>) {
    let (world, checks) = workspace_world();
    let init = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&world.dir)
        .status()
        .unwrap();
    assert!(init.success());
    (world, checks)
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
