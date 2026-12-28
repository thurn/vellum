//! After listing a family that had no kept listing, the gate drops each check the change
//! cannot affect (see `checks/unaffected.rs`).

use super::*;
use ignite_core::protocol::hub::OpenRegression;

/// [`REPOSITORY`], whose client family is listed without a build, with `extra` in its table.
fn listing_free(extra: &str) -> World {
    let manifest = REPOSITORY.replace(
        "list = \"lister client-interface\"",
        &format!("list = \"lister client-interface\"\nlist_needs = []\n{extra}"),
    );
    repository_using(&manifest, FakeHistory::default())
}

fn gate_of(world: &World, trees: FakeTrees) -> GateRun {
    let gated = daemon(world, memory(), trees).gate(
        &world.ctx,
        &TreeId::new("tree-01").unwrap(),
        &landing(),
    );
    assert!(gated.run.passed(), "{gated:?}");
    gated
}

fn ran(gated: &GateRun) -> Vec<&str> {
    gated.run.outcomes.iter().map(|(c, _)| c.as_str()).collect()
}

/// A landing that changed two documentation files, on a tip no machine had listed, ran 1,692
/// checks that read neither.
#[test]
fn a_docs_change_with_no_kept_listing_runs_only_the_check_that_reads_the_docs() {
    let world = listing_free("");
    let gated = gate_of(&world, tree_with(&world, &["docs/ignite.md"]));

    assert_eq!(list_commands(&world), 2, "both jsonl families are listed");
    assert_eq!(ran(&gated), ["markdown:format"]);
    assert_eq!(
        gated.run.unaffected,
        [name("client-interface:hover")].into()
    );
    assert_eq!(gated.scoped, ["markdown"]);
    assert!(world.builds.requests().is_empty(), "nothing was built");
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(
        text.contains("1 check left out after listing: the change touches none of their inputs"),
        "{text}"
    );
}

/// The commit subject's check reads the commit message, which no input names.
#[test]
fn an_always_set_check_that_names_no_changed_input_still_runs() {
    let world = listing_free("");
    *world.launcher.listing.lock().unwrap() = format!(
        "{{\"check\": \"client-interface:hover\"}}\n\
         {{\"check\": \"markdown:subject\"}}\n{NEXTEST_LISTING}\n"
    );
    let gated = gate_of(&world, tree_with(&world, &["docs/ignite.md"]));
    assert_eq!(ran(&gated), ["markdown:subject"]);
}

#[test]
fn a_check_named_by_gate_inputs_still_runs() {
    let world = listing_free("gate_inputs = { \"client-interface:hover\" = [\"docs/ignite.md\"] }");
    let gated = gate_of(&world, tree_with(&world, &["docs/ignite.md"]));
    assert!(ran(&gated).contains(&"client-interface:hover"), "{gated:?}");
}

#[test]
fn a_check_whose_regression_the_ticket_fixes_still_runs() {
    let world = listing_free("");
    world.hub.set_open_regressions(vec![OpenRegression {
        check: name("client-interface:hover"),
        ticket: "tk.7".parse().unwrap(),
        off: false,
        retiring: false,
    }]);
    let gated = gate_of(&world, tree_with(&world, &["docs/ignite.md"]));
    assert!(ran(&gated).contains(&"client-interface:hover"), "{gated:?}");
}

/// The change deletes a file one check's own pattern covered, so only that check runs.
#[test]
fn a_check_with_a_deleted_input_still_runs() {
    let world = listing_free("");
    world
        .git
        .set_object("data/client/layout.json", Oid::new("a".repeat(40)).unwrap());
    let manifest_reads_no_layout = world.launcher.listing.lock().unwrap().replace(
        "{\"check\": \"client-interface:hover\"}",
        "{\"check\": \"client-interface:hover\", \"inputs\": [\"docs/*.md\"]}\n\
         {\"check\": \"client-interface:press\"}",
    );
    *world.launcher.listing.lock().unwrap() = manifest_reads_no_layout;
    let mut trees = tree_with(&world, &["docs/old.md"]);
    trees.deleted = trees.changed.clone();
    let gated = gate_of(&world, trees);
    assert!(ran(&gated).contains(&"client-interface:hover"), "{gated:?}");
    assert_eq!(
        gated.run.unaffected,
        [name("client-interface:press")].into()
    );
}

/// A Rust test whose run-time reads were never recorded may read the changed file.
#[test]
fn a_check_with_unknown_reads_still_runs() {
    let manifest = REPOSITORY.replace(
        "adapter = \"nextest\"",
        "adapter = \"nextest\"\npackage_inputs = { other = [\"docs/**\"] }",
    );
    let world = repository_using(&manifest, FakeHistory::default());
    *world.launcher.nextest_run.lock().unwrap() =
        r#"{"type":"test","event":"ok","name":"core::core$a"}"#.to_owned();
    let gated = gate_of(&world, tree_with(&world, &["docs/ignite.md"]));
    assert!(ran(&gated).contains(&"rust:core::a"), "{gated:?}");
}

const SKIP: &str = r#"gate_skip_under = ["docs"]"#;
const GUIDE: &str = "docs/guide/intro.md";

fn scoped_tree(world: &World, paths: &[&str]) -> FakeTrees {
    let mut trees = tree_with(world, paths);
    trees.tracked.push(GUIDE.to_owned());
    trees
}

#[test]
fn gate_skip_under_requires_literal_parents_and_a_jsonl_listing() {
    let load = |family: &str, dir: &str| {
        let section = format!("[family.{family}]");
        let text = REPOSITORY.replace(&section, &format!("{section}\ngate_skip_under = ['{dir}']"));
        ignite_core::manifest::Manifest::from_files(&[("checks/test.toml".into(), text)])
    };
    assert!(load("client-interface", "src/plugins").is_ok());
    for dir in ["", ".", "/root", "a/../b", "a//b", "a/*", "a/**", r"a\b"] {
        assert_eq!(
            load("client-interface", dir).unwrap_err().key,
            "family.client-interface.gate_skip_under"
        );
    }
    assert_eq!(
        load("rust", "src").unwrap_err().key,
        "family.rust.gate_skip_under"
    );
}

#[test]
fn a_single_child_skips_a_cold_listing_and_its_build_but_tip_discovers_every_family() {
    let manifest = REPOSITORY.replace(
        "[family.client-interface]",
        &format!("[family.client-interface]\n{SKIP}"),
    );
    let world = repository_using(&manifest, FakeHistory::default());
    let mut trees = scoped_tree(&world, &[GUIDE, "docs/guide/old.md"]);
    trees.deleted.push("docs/guide/old.md".into());
    let gated = gate_of(&world, trees);
    assert_eq!(gated.run.unselectable, ["client-interface"]);
    assert_eq!(list_commands(&world), 1);
    assert!(world.builds.requests().is_empty());
    assert_eq!(ran(&gated), ["markdown:format"]);

    listed_at_the_tip(&world);
    assert!(
        world
            .launcher
            .commands("lister")
            .iter()
            .any(|args| args[1] == "client-interface")
    );
    assert!(
        world
            .builds
            .requests()
            .iter()
            .any(|(_, product, _)| product == "client")
    );
    let before = (list_commands(&world), world.builds.requests().len());
    let warm = gate_of(&world, scoped_tree(&world, &[GUIDE]));
    assert!(
        warm.run
            .out_of_scope
            .contains(&"client-interface".to_owned())
    );
    assert_eq!(
        (list_commands(&world), world.builds.requests().len()),
        before
    );
}

#[test]
fn ambiguous_changes_and_moves_outside_one_child_use_normal_discovery() {
    for paths in [
        vec![],
        vec!["docs/ignite.md"],
        vec![GUIDE, "docs/guidebook/old.md"],
        vec![GUIDE, "other/guide/old.md"],
        vec![GUIDE, "docs/guide/../old.md"],
    ] {
        let world = listing_free(SKIP);
        let mut trees = scoped_tree(&world, &paths);
        if paths.len() > 1 {
            trees.deleted.push(paths[1].to_owned());
        }
        let gated = gate_of(&world, trees);
        assert!(gated.run.unselectable.is_empty(), "{paths:?}");
        assert!(
            world
                .launcher
                .commands("lister")
                .iter()
                .any(|args| args[1] == "client-interface"),
            "{paths:?}"
        );
    }
}

#[test]
fn declared_inputs_and_a_regression_override_the_exclusion() {
    let world = listing_free(r#"gate_skip_under = ["data"]"#);
    let gated = gate_of(&world, tree_with(&world, &["data/client/layout.json"]));
    assert!(ran(&gated).contains(&"client-interface:hover"));

    let world = listing_free(SKIP);
    world.hub.set_open_regressions(vec![OpenRegression {
        check: name("client-interface:hover"),
        ticket: "tk.7".parse().unwrap(),
        off: false,
        retiring: false,
    }]);
    let gated = gate_of(&world, scoped_tree(&world, &[GUIDE]));
    assert!(ran(&gated).contains(&"client-interface:hover"));
}

#[test]
fn a_named_gate_input_outside_the_listed_inputs_wins_with_either_cache_state() {
    for warm in [false, true] {
        let world = listing_free(&format!(
            "{SKIP}\ngate_inputs = {{ \"client-interface:hover\" = [\"docs/**\"] }}"
        ));
        if warm {
            listed_at_the_tip(&world);
        }
        let gated = gate_of(&world, scoped_tree(&world, &[GUIDE]));
        assert!(ran(&gated).contains(&"client-interface:hover"), "{gated:?}");
    }
}

#[test]
fn a_previous_listing_can_disprove_a_subtree_exclusion() {
    let world = listing_free(SKIP);
    let checks = daemon(&world, memory(), scoped_tree(&world, &[GUIDE]));
    let previous = serde_json::json!({
        "sources": "0".repeat(64),
        "checks": [{"check": "client-interface:hover", "inputs": ["docs/**"]}]
    });
    checks.keep_names(
        "client-interface",
        &serde_json::from_value(previous).unwrap(),
    );
    let gated = checks.gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &landing());
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(list_commands(&world), 2);
    // The new listing no longer names that input, so normal selection drops the check.
    assert!(
        gated
            .run
            .unaffected
            .contains(&name("client-interface:hover"))
    );
}

#[test]
fn an_unresolved_listing_key_cannot_prove_an_exclusion() {
    let world = listing_free(SKIP);
    let mut trees = scoped_tree(&world, &[GUIDE]);
    trees.graph = CrateGraph::default();
    let gated = daemon(&world, memory(), trees).gate(
        &world.ctx,
        &TreeId::new("tree-01").unwrap(),
        &landing(),
    );
    assert!(gated.run.unselectable.is_empty(), "{gated:?}");
    assert!(
        !gated.run.passed(),
        "missing crate:core must block the gate: {gated:?}"
    );
    assert!(format!("{gated:?}").contains("core"));
}
