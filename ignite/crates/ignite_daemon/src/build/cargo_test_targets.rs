//! Cargo package selection through the build manager's test products.

use super::*;
use crate::build::cargo::{expand, members};

/// A command without `{packages}` builds the same thing for any packages, so it compares no
/// feature trees and is one request whichever packages its callers name.
#[test]
fn a_command_without_packages_compares_no_features() {
    let f = fixture("fixed", false);
    f.manager.ensure(&tree(), "fixed", &names(&["a"]));
    let second = f.manager.ensure(&tree(), "fixed", &names(&["b"]));
    assert_eq!((second, f.launcher.tree_runs()), (BuildResult::Current, 0));
}

/// A cargo-nextest run selects the packages the build selected, so it compiles nothing more:
/// the packages named when their features match the whole workspace's, and none, the whole
/// workspace, when they differ.
#[test]
fn a_command_selects_the_packages_its_build_selects() {
    let f = fixture("selected", false);
    let a = names(&["a"]);
    assert_eq!(f.manager.selected(&tree(), "tests", &a), a);
    assert_eq!(f.manager.selected(&tree(), "fixed", &a), a);
    let f = fixture("selected-whole", false);
    f.launcher.with(|s| {
        s.subset_tree = "serde v1.0.0|std\n".into();
        s.whole_tree = "serde v1.0.0|derive,std\n".into();
    });
    assert!(f.manager.selected(&tree(), "tests", &a).is_empty());
}

#[test]
fn a_test_target_selection_requires_features_for_every_package() {
    let f = package_fixture("test-targets-incomplete");
    f.launcher.with(|s| {
        s.subset_tree = "a v0.1.0 (/t/a)|\n".into();
    });
    let both = names(&["a", "b"]);
    assert!(
        f.manager
            .selected(&tree(), "test-targets", &both)
            .is_empty()
    );
}

/// Every Ignite test build compiled every workspace test target, whatever the gate needed. A
/// command with `{packages}` before `--tests` builds the named packages alone, and a later
/// run of fewer of them builds nothing. Naming none still builds every package.
#[test]
fn a_narrow_test_build_leaves_out_the_other_packages_targets() {
    let f = package_fixture("test-targets");
    let build = |packages: &[&str]| f.manager.ensure(&tree(), "test-targets", &names(packages));
    assert!(matches!(build(&["a", "b"]), BuildResult::Built { .. }));
    assert_eq!(build(&["a"]), BuildResult::Current);
    assert!(matches!(build(&[]), BuildResult::Built { .. }));
    let command = ["cargo", "test", "--no-run"];
    let narrow = [&command[..], &["-p", "a", "-p", "b", "--tests"]].concat();
    let whole = [&command[..], &["--workspace", "--tests"]].concat();
    assert_eq!(f.launcher.builds(), [names(&narrow), names(&whole)]);
}

/// A downstream selection whose features match the workspace builds only those packages' test
/// targets. When a feature change causes that selection to diverge from the workspace, it falls
/// back to `--workspace --tests` so coverage stays complete.
#[test]
fn a_narrow_test_build_falls_back_to_the_workspace_after_a_feature_change() {
    let f = package_fixture("test-targets-feature-change");
    let build = |packages: &[&str]| f.manager.ensure(&tree(), "test-targets", &names(packages));
    assert!(matches!(build(&["a", "b"]), BuildResult::Built { .. }));
    assert_eq!(
        f.manager
            .selected(&tree(), "test-targets", &names(&["a", "b"])),
        names(&["a", "b"])
    );
    f.git.set_object("Cargo.lock", oid('2'));
    f.launcher.with(|s| {
        s.subset_tree = "a v0.1.0 (/t/a)|extra\nb v0.1.0 (/t/b)|\n".into();
    });
    assert!(
        f.manager
            .selected(&tree(), "test-targets", &names(&["a", "b"]))
            .is_empty()
    );
    assert!(matches!(build(&["a", "b"]), BuildResult::Built { .. }));
    let command = ["cargo", "test", "--no-run"];
    let narrow = [&command[..], &["-p", "a", "-p", "b", "--tests"]].concat();
    let whole = [&command[..], &["--workspace", "--tests"]].concat();
    assert_eq!(f.launcher.builds(), [names(&narrow), names(&whole)]);
}

/// `cargo metadata` output for one workspace at the checkout's root whose packages sit under
/// two directories, `game/` and `app/`; `ui` depends on `rules`.
const SHARED: &str = r#"{
  "packages": [
    {"name": "rules", "manifest_path": "/r/game/rules/Cargo.toml", "dependencies": []},
    {"name": "search", "manifest_path": "/r/game/search/Cargo.toml", "dependencies": []},
    {"name": "ui", "manifest_path": "/r/app/ui/Cargo.toml",
     "dependencies": [{"name": "rules", "kind": null, "path": "/r/game/rules"}]},
    {"name": "shell", "manifest_path": "/r/app/shell/Cargo.toml", "dependencies": []}
  ],
  "workspace_root": "/r",
  "workspace_members": []
}"#;

fn shared_graph() -> CrateGraph {
    let mut graph = CrateGraph::default();
    graph.add_workspace(SHARED, "/r").unwrap();
    graph
}

#[test]
fn compile_inputs_follow_selected_packages_and_their_dependencies() {
    let graph = shared_graph();
    let mut tests = tests_in("", &[]);
    let data = InputPattern::Path("data/rules.json".to_owned());
    tests.inputs.push(data.clone());
    tests
        .compile_inputs
        .insert("rules".to_owned(), names(&["data/rules.json"]));

    for package in ["rules", "ui"] {
        let patterns = expand(&tests, &names(&[package]), &graph).unwrap();
        assert!(patterns.contains(&data), "{package}: {patterns:?}");
    }
    let independent = expand(&tests, &names(&["shell"]), &graph).unwrap();
    assert!(!independent.contains(&data), "{independent:?}");
    let whole = expand(&tests, &[], &graph).unwrap();
    assert!(whole.contains(&data), "{whole:?}");
}

/// The same packages as two workspaces, each with its lock file in its own directory.
fn split_graph() -> CrateGraph {
    let mut graph = CrateGraph::default();
    for (dir, packages) in [("game", ["rules", "search"]), ("app", ["ui", "shell"])] {
        let listed: Vec<String> = packages
            .iter()
            .map(|name| {
                format!(r#"{{"name": "{name}", "manifest_path": "/r/{dir}/{name}/Cargo.toml", "dependencies": []}}"#)
            })
            .collect();
        let metadata = format!(
            r#"{{"packages": [{}], "workspace_root": "/r/{dir}", "workspace_members": []}}"#,
            listed.join(",")
        );
        graph.add_workspace(&metadata, "/r").unwrap();
    }
    graph
}

fn crates(list: &[&str]) -> Vec<InputPattern> {
    list.iter()
        .map(|name| InputPattern::Crate((*name).to_owned()))
        .collect()
}

/// With one workspace at the root holding packages under `game/` and `app/`, a product in
/// `game/` must still build, hash and list only `game/`'s packages: `crate-closure` names only
/// them, a whole build excludes each package under `app/` besides the product's own `exclude`,
/// and a nextest family's list command for it does the same.
#[test]
fn a_directory_of_a_shared_workspace_selects_only_its_own_packages() {
    let graph = shared_graph();
    let game = tests_in("game", &["search"]);
    let expanded = expand(&game, &[], &graph).unwrap();
    assert_eq!(expanded, crates(&["rules"]));
    let all_of_game = tests_in("game", &[]);
    assert_eq!(
        expand(&all_of_game, &[], &graph).unwrap(),
        crates(&["rules", "search"])
    );
    let exclude = whole_exclude(&game, &graph);
    assert_eq!(exclude, ["ui", "shell", "search"]);
    let args = command(&game.build, &[], &exclude);
    let whole = "cargo test --no-run --workspace --exclude ui --exclude shell --exclude search";
    assert_eq!(args.join(" "), whole);
    let list = crate::checks::adapters::nextest_list_command(
        Some("cargo nextest list {packages}"),
        &[],
        &exclude,
    );
    assert_eq!(
        list.join(" "),
        "cargo nextest list --workspace --exclude ui --exclude shell --exclude search"
    );
    // A package outside the directory is never selected with `-p`.
    assert_eq!(members(&game, &names(&["rules", "ui"]), &graph), ["rules"]);
    assert_eq!(
        whole_exclude(&tests_in("app", &[]), &graph),
        ["rules", "search"]
    );
}

/// With a workspace in each directory, as before the workspaces were merged, the arguments are
/// exactly what they were: only the product's own `exclude`, and no package of the other
/// workspace.
#[test]
fn a_workspace_in_each_directory_gives_the_arguments_of_before() {
    let graph = split_graph();
    let game = tests_in("game", &["search"]);
    assert_eq!(expand(&game, &[], &graph).unwrap(), crates(&["rules"]));
    let exclude = whole_exclude(&game, &graph);
    assert_eq!(exclude, ["search"]);
    assert_eq!(
        command(&game.build, &[], &exclude).join(" "),
        "cargo test --no-run --workspace --exclude search"
    );
    assert_eq!(members(&game, &names(&["rules", "ui"]), &graph), ["rules"]);
    let rootless = Product {
        dir: None,
        ..tests_in("game", &[])
    };
    assert!(whole_exclude(&rootless, &graph).is_empty());
    assert_eq!(
        members(&rootless, &names(&["rules", "ui"]), &graph),
        ["rules", "ui"]
    );
}

#[test]
fn lock_inputs_expire_only_the_product_that_reaches_the_change() {
    let f = fixture("lock-inputs", false);
    let lock = r#"version = 4
[[package]]
name = "a"
version = "1.0.0"
[[package]]
name = "b"
version = "1.0.0"
dependencies = ["a", "extra"]
[[package]]
name = "extra"
version = "1.0.0"
source = "registry+one"
checksum = "old"
"#;
    f.git.set_worktree_file("Cargo.lock", lock);
    let build = |name| f.manager.ensure(&tree(), "tests", &names(&[name]));
    assert!(matches!(build("a"), BuildResult::Built { .. }));
    assert!(matches!(build("b"), BuildResult::Built { .. }));
    f.git.set_object("Cargo.lock", oid('2'));
    f.git
        .set_worktree_file("Cargo.lock", &lock.replace("old", "new"));
    assert_eq!(build("a"), BuildResult::Current);
    assert!(matches!(build("b"), BuildResult::Built { .. }));
}
