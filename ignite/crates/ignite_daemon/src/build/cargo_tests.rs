//! Cargo's package arguments and the feature comparison: a subset whose features differ builds
//! the whole workspace, and a product's `exclude` leaves packages out of it.

use super::*;
use crate::build::cargo::{expand, members};

fn feature_differences(whole: &str, subset: &str) -> Vec<String> {
    crate::build::cargo::compare(whole, subset, &[]).differing
}

/// Every tip round's Rust batches failed with "enables different features than the whole
/// workspace", because a batch builds a few packages and the repository's workspace enables different
/// features for nearly every subset. Such a subset now builds the whole workspace instead.
#[test]
fn a_subset_that_changes_shared_features_builds_the_whole_workspace() {
    let f = fixture("features", false);
    f.launcher.with(|s| {
        s.subset_tree = "a v0.1.0 (/t/a)|\nserde v1.0.0|default,std (*)\nlibc v0.2.0|\n".into();
        s.whole_tree = "a v0.1.0 (/t/a)|\nserde v1.0.0|default,derive,std\nlibc v0.2.0|\n".into();
    });
    let result = f.manager.ensure(&tree(), "tests", &names(&["a"]));
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    let builds = f.launcher.builds();
    assert_eq!(builds.len(), 1);
    assert!(builds[0].contains(&"--workspace".to_owned()), "{builds:?}");
    assert!(!builds[0].contains(&"-p".to_owned()), "{builds:?}");
    // The comparison is remembered until a Cargo file changes, and the whole build is current.
    f.manager.ensure(&tree(), "tests", &names(&["a"]));
    assert_eq!(f.launcher.tree_runs(), 2);
    assert_eq!(f.launcher.builds().len(), 1);
    f.git.set_object("Cargo.lock", oid('2'));
    f.manager.ensure(&tree(), "tests", &names(&["a"]));
    assert_eq!(f.launcher.tree_runs(), 4);
}

/// The Rust families built the workspace without one package while the test binaries' build
/// took the whole workspace, so Cargo compiled every crate twice with different features. A
/// product's `exclude` now leaves the package out of its whole build and of the comparison.
#[test]
fn a_whole_build_and_its_feature_tree_leave_out_excluded_packages() {
    let f = fixture("exclude", false);
    f.launcher
        .with(|s| s.subset_tree = "serde v1.0.0|std\n".into());
    f.manager.ensure(&tree(), "tests-less-b", &names(&["a"]));
    let less_b = names(&["cargo", "test", "--no-run", "--workspace", "--exclude", "b"]);
    assert_eq!(f.launcher.builds(), std::slice::from_ref(&less_b));
    let whole_tree = f
        .launcher
        .with(|s| s.runs.iter().any(|r| r.args.ends_with(&less_b[3..])));
    assert!(whole_tree, "the whole feature tree did not leave out b");
}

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
fn feature_differences_ignore_feature_nodes_and_repeats() {
    let whole = "x v1|a,b\nx feature \"a\"\nx v1|a,b (*)\ny v2|\n";
    assert!(feature_differences(whole, "x v1|a,b\ny v2|\n").is_empty());
    assert_eq!(feature_differences(whole, "x v1|a\n"), ["x"]);
}

/// Listing a family builds the whole workspace when it cannot reuse a listing, and running its
/// uncached checks then asks for only those checks' packages. When their features match the whole
/// workspace's, the binaries are already built and must not run or record a second build.
#[test]
fn a_subset_is_current_when_the_whole_workspace_is_already_current() {
    let f = fixture("whole-covers-subset", false);
    let whole = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(whole, BuildResult::Built { .. }), "{whole:?}");
    let subset = f.manager.ensure(&tree(), "tests", &names(&["a"]));
    assert_eq!(subset, BuildResult::Current);
    assert_eq!(f.launcher.builds().len(), 1);
}

fn package_fixture(name: &str) -> Fixture {
    let f = fixture(name, false);
    f.launcher.with(|s| {
        s.whole_tree.push_str("b v0.1.0 (/t/b)|\n");
        s.subset_tree.clone_from(&s.whole_tree);
    });
    fs::create_dir(f.dir.join("target")).unwrap();
    fs::write(f.dir.join("target/tests"), "binary").unwrap();
    f
}

fn build_pair(f: &Fixture) {
    let result = f.manager.ensure(&tree(), "tests", &names(&["b", "a"]));
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(
        f.launcher.builds(),
        [names(&["cargo", "test", "--no-run", "-p", "a", "-p", "b"])]
    );
}

#[test]
fn a_later_subset_uses_the_larger_build_but_keeps_its_own_test_selection() {
    let f = package_fixture("later-subset");
    build_pair(&f);
    let a = names(&["a"]);
    assert!(f.manager.current(&tree(), "tests", &a));
    assert_eq!(f.manager.ensure(&tree(), "tests", &a), BuildResult::Current);
    assert_eq!(f.manager.selected(&tree(), "tests", &a), a);
    assert_eq!(f.launcher.builds().len(), 1);
    assert_eq!(f.launcher.tree_runs(), 3);
    // The binaries shared a build, but only b reads the edited source.
    f.git.set_object("b", oid('2'));
    assert!(f.manager.current(&tree(), "tests", &a));
    assert_eq!(f.manager.ensure(&tree(), "tests", &a), BuildResult::Current);
    let b = names(&["b"]);
    assert!(!f.manager.current(&tree(), "tests", &b));
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &b),
        BuildResult::Built { .. }
    ));
    assert_eq!(
        f.launcher.builds()[1..],
        [names(&["cargo", "test", "--no-run", "-p", "b"])]
    );
}

#[test]
fn a_larger_build_cannot_cover_a_changed_dependency_or_invalid_outputs() {
    for case in ["dependency", "missing", "empty", "suspect", "forgotten"] {
        let f = package_fixture(case);
        build_pair(&f);
        let target = f.dir.join("target");
        match case {
            "dependency" => f.git.set_object("a", oid('2')),
            "missing" => fs::remove_dir_all(target).unwrap(),
            "empty" => fs::remove_file(target.join("tests")).unwrap(),
            "suspect" => crate::build::repair::mark_suspect(&target),
            "forgotten" => f.manager.forget(&tree()),
            _ => unreachable!(),
        }
        let b = names(&["b"]);
        assert!(!f.manager.current(&tree(), "tests", &b), "{case}");
        assert!(
            matches!(
                f.manager.ensure(&tree(), "tests", &b),
                BuildResult::Built { .. }
            ),
            "{case}"
        );
        assert_eq!(f.launcher.builds().len(), 2);
    }
}

#[test]
fn a_failed_pair_does_not_supply_a_subset_or_fail_it() {
    let f = package_fixture("failed-pair");
    f.launcher
        .with(|s| s.fail_with.push_back("compile error".into()));
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &names(&["a", "b"])),
        BuildResult::Failed { .. }
    ));
    let a = names(&["a"]);
    assert!(!f.manager.current(&tree(), "tests", &a));
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &a),
        BuildResult::Built { .. }
    ));
    assert_eq!(f.launcher.builds().len(), 2);
}

#[test]
fn a_remembered_subset_failure_still_requires_an_explicit_retry() {
    let f = package_fixture("subset-failure");
    let a = names(&["a"]);
    f.launcher
        .with(|s| s.fail_with.push_back("compile error".into()));
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &a),
        BuildResult::Failed { .. }
    ));
    f.manager.ensure(&tree(), "tests", &names(&["a", "b"]));
    assert!(!f.manager.current(&tree(), "tests", &a));
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &a),
        BuildResult::Failed { .. }
    ));
    assert_eq!(f.launcher.builds().len(), 2);
}

#[test]
fn both_package_selections_must_match_the_workspace_features() {
    for case in ["different", "unknown-subset", "unknown-pair"] {
        let f = package_fixture(case);
        if case == "unknown-pair" {
            f.launcher.with(|s| s.subset_tree.clear());
        }
        build_pair(&f);
        f.launcher.with(|s| {
            s.subset_tree = match case {
                "different" => "a v0.1.0 (/t/a)|extra\n",
                "unknown-subset" => "",
                _ => "a v0.1.0 (/t/a)|\n",
            }
            .into();
        });
        let a = names(&["a"]);
        assert!(!f.manager.current(&tree(), "tests", &a));
        assert!(matches!(
            f.manager.ensure(&tree(), "tests", &a),
            BuildResult::Built { .. }
        ));
        let builds = f.launcher.builds();
        assert_eq!(builds.len(), 2);
        assert_eq!(
            builds[1].contains(&"--workspace".to_owned()),
            case == "different"
        );
    }
}

/// The whole workspace's feature tree is shared by every tree at the same state of the Cargo
/// files, and Cargo names each local package with its directory, which differs between trees.
/// Every workspace package compared as different, so `ignite test` in any tree but the first
/// built the whole workspace's test binaries. A local package now compares without its
/// directory, and a git source still compares in full.
#[test]
fn a_feature_tree_from_another_tree_still_matches() {
    let whole = "a v0.1.0 (/trees/tree-01/a)|\nserde v1.0.0|std\n\
                 n v1.0.0 (https://github.com/o/n#c8d6e3ef)|\nw v0.1.0 (C:\\t1\\w)|x\n";
    let subset = "a v0.1.0 (/trees/tree-02/a)|\nserde v1.0.0|std\n\
                  n v1.0.0 (https://github.com/o/n#c8d6e3ef)|\nw v0.1.0 (C:\\t2\\w)|x\n";
    assert!(feature_differences(whole, subset).is_empty());
    let other_rev = "n v1.0.0 (https://github.com/o/n#0000)|\n";
    assert_eq!(feature_differences(whole, other_rev), ["n"]);
    let f = fixture("selected-other-tree", false);
    f.launcher.with(|s| {
        s.subset_tree = "a v0.1.0 (/trees/tree-02/a)|\nserde v1.0.0|std\n".into();
        s.whole_tree = "a v0.1.0 (/trees/tree-01/a)|\nserde v1.0.0|std\n".into();
    });
    let a = names(&["a"]);
    assert_eq!(f.manager.selected(&tree(), "tests", &a), a);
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

fn tests_in(dir: &str, exclude: &[&str]) -> Product {
    Product {
        build: "cargo test --no-run {packages}".to_owned(),
        dir: Some(dir.to_owned()),
        inputs: vec![InputPattern::CrateClosure],
        outputs: vec!["target".to_owned()],
        used_outputs: Vec::new(),
        cold_gb: None,
        programs: Vec::new(),
        test_programs: std::collections::BTreeMap::new(),
        compiles: true,
        grows: false,
        exclude: names(exclude),
    }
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

/// The request comes from the sweep's own process, so its core count crosses the host protocol.
#[test]
fn an_overdue_native_sweep_builds_on_no_more_cores_than_it_was_given() {
    use ignite_core::protocol::host::BuildWho;
    for (sweep_cores, cores) in [(None, 1), (Some(3), 3)] {
        let f = fixture(&format!("native-sweep-{cores}"), false);
        let who = BuildFor {
            class: Class::Idle,
            ticket: None,
            session: None,
            retry_failure: false,
            reserve: Some(Reserve::Sweep),
            sweep_cores,
            family: None,
        };
        let sent = serde_json::to_string(&BuildWho::from(&who)).unwrap();
        let who = serde_json::from_str::<BuildWho>(&sent).unwrap().into();
        let result = f.manager.ensure_for(&tree(), "tests", &names(&["b"]), &who);
        assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
        f.launcher.with(|launched| {
            let build = launched.runs.iter().rfind(|r| r.args[1] == "test").unwrap();
            assert_eq!((build.cores, build.class), (cores, Class::Tip));
            for spec in &launched.runs {
                assert_eq!(spec.reserve, Some(Reserve::Sweep));
                assert!(cores > 1 || !spec.grows);
            }
        });
    }
}

fn subset(f: &Fixture, name: &'static str) -> thread::JoinHandle<BuildResult> {
    let manager = Arc::clone(&f.manager);
    thread::spawn(move || manager.ensure(&tree(), "tests", &names(&[name])))
}

#[test]
fn pending_subsets_run_once_and_publish_each_exact_state() {
    let f = fixture("combined-packages", true);
    let manager = Arc::clone(&f.manager);
    let other = thread::spawn(move || manager.ensure(&tree(), "lint", &[]));
    f.launcher.wait_for(|s| s.active == 1);
    let a = subset(&f, "a");
    let b = subset(&f, "b");
    until_waiting(&f.manager, (0, 2));
    for _ in 0..3 {
        f.launcher.release_one();
    }
    assert!(matches!(other.join().unwrap(), BuildResult::Built { .. }));
    let results = [a.join().unwrap(), b.join().unwrap()];
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, BuildResult::Built { .. }))
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, BuildResult::Current))
            .count(),
        1
    );
    for packages in [names(&["a"]), names(&["b"]), names(&["b", "a"])] {
        assert!(matches!(
            f.manager.ensure(&tree(), "tests", &packages),
            BuildResult::Current
        ));
    }
    assert_eq!(
        f.launcher.builds(),
        [
            names(&["cargo", "clippy", "--workspace"]),
            names(&["cargo", "test", "--no-run", "-p", "a", "-p", "b"]),
        ]
    );
    assert_eq!(f.launcher.with(|s| s.max_active), 1);
}

#[test]
fn a_failed_union_cannot_attribute_a_failure_to_a_subset() {
    let f = fixture("failed-union", true);
    let manager = Arc::clone(&f.manager);
    let other = thread::spawn(move || manager.ensure(&tree(), "lint", &[]));
    f.launcher.wait_for(|s| s.active == 1);
    let a = subset(&f, "a");
    let b = subset(&f, "b");
    until_waiting(&f.manager, (0, 2));
    f.launcher.release_one();
    other.join().unwrap();
    f.launcher.wait_for(|s| s.builds == 2);
    f.launcher
        .with(|s| s.fail_with.push_back("cannot compile union".into()));
    for _ in 0..3 {
        f.launcher.release_one();
    }
    let wall = [a.join().unwrap(), b.join().unwrap()]
        .into_iter()
        .map(|r| {
            let BuildResult::Built { usage, .. } = r else {
                panic!("a single build should succeed")
            };
            usage.wall_s
        })
        .sum::<f64>();
    assert!((wall - 9.0).abs() < f64::EPSILON);
    assert_eq!(f.launcher.builds().len(), 4);
    assert!(
        !f.manager.is_current(
            &f.manager
                .plan(&tree(), "tests", &names(&["a", "b"]))
                .unwrap()
        )
    );
}

#[test]
fn unions_require_the_same_checkout_toolchain_and_cargo_arguments() {
    let f = fixture("isolated-packages", false);
    let a = f.manager.plan(&tree(), "tests", &names(&["a"])).unwrap();
    let b = f.manager.plan(&tree(), "tests", &names(&["b"])).unwrap();
    assert!(pending::compatible(&a, &b));
    for flag in [
        "--features native",
        "--profile release",
        "--locked",
        "--target cross",
        "--no-default-features",
    ] {
        let mut other = b.clone();
        other.product.build.push(' ');
        other.product.build.push_str(flag);
        assert!(!pending::compatible(&a, &other));
    }
    let mut other = b.clone();
    other.request.tree = TreeId::new("tree-02").unwrap();
    assert!(!pending::compatible(&a, &other));
    let mut other = b.clone();
    other.product.dir = Some("elsewhere".to_owned());
    assert!(!pending::compatible(&a, &other));
    let mut other = b.clone();
    other.product.outputs = names(&["nested/target"]);
    assert!(!pending::compatible(&a, &other));
    let mut other = b.clone();
    other.cargo_state = hash_of(&[], &names(&["new toolchain"]));
    assert!(!pending::compatible(&a, &other));
    for crates in [Vec::new(), names(&["a"]), Vec::new()] {
        let mut other = b.clone();
        other.measurement = Some(rejoin::Measurement::new(other.hash.clone(), &crates));
        assert!(!pending::compatible(&a, &other));
        assert!(!pending::compatible(&other, &other));
    }
}

#[test]
fn a_waiting_writer_includes_new_requests_only_after_the_reader_finishes() {
    let f = fixture("consumer-before-union", true);
    let outputs = names(&["target"]);
    let reader = hold_outputs(&f.dir, &outputs, Use::Read).unwrap();
    let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
    let work = steps.begin(
        crate::steps::Kind::Verb("check".to_owned()),
        crate::steps::Work::default(),
    );
    let activity = Arc::clone(&work);
    let manager = Arc::clone(&f.manager);
    let a = thread::spawn(move || {
        let _entered = activity.enter();
        manager.ensure(&tree(), "tests", &names(&["a"]))
    });
    while work.waits().is_empty() {
        assert!(!a.is_finished() && f.launcher.builds().is_empty());
        thread::yield_now();
    }
    let b = subset(&f, "b");
    until_waiting(&f.manager, (0, 1));
    assert!(f.launcher.builds().is_empty());
    drop(reader);
    f.launcher.wait_for(|s| s.active == 1);
    assert!(
        f.manager
            .try_writer(&f.dir, &names(&["elsewhere"]))
            .unwrap()
            .is_some()
    );
    assert!(matches!(
        product_lock(&f.dir).unwrap().try_lock(),
        Err(fs::TryLockError::WouldBlock)
    ));
    f.launcher.release_one();
    f.launcher.release_one();
    assert!(matches!(a.join().unwrap(), BuildResult::Built { .. }));
    assert!(matches!(b.join().unwrap(), BuildResult::Current));
    let _next_reader = hold_outputs(&f.dir, &outputs, Use::Read).unwrap();
    assert!(
        f.manager
            .is_current(&f.manager.plan(&tree(), "tests", &names(&["b"])).unwrap())
    );
}

#[test]
fn only_active_waiters_with_unchanged_inputs_join() {
    let f = fixture("stale-waiter", false);
    let a = f.manager.plan(&tree(), "tests", &names(&["a"])).unwrap();
    let b = f.manager.plan(&tree(), "tests", &names(&["b"])).unwrap();
    let queue = || lock(&f.manager.state).pending.queue(&b, false).unwrap();
    let request = queue();
    assert!(f.manager.collect_pending(&a, true).is_none());
    assert!(f.manager.collect_pending(&a, false).is_some());
    drop(request);
    assert!(f.manager.collect_pending(&a, false).is_none());
    let _next = queue();
    f.git.set_object("b", oid('2'));
    assert!(f.manager.collect_pending(&a, false).is_none());
}

#[test]
fn members_of_a_failed_union_each_build_alone_once() {
    let f = fixture("solo-after-union", false);
    let plan = |name| f.manager.plan(&tree(), "tests", &names(&[name])).unwrap();
    let (a, b) = (plan("a"), plan("b"));
    let queue = |p: &Plan| lock(&f.manager.state).pending.queue(p, false).unwrap();
    let waiting_b = queue(&b);
    let failed = f.manager.collect_pending(&a, false).unwrap();
    failed.publish(&f.manager, &mut lock(&f.manager.state), false);
    // A later owner neither pulls b into a second union nor does b start one.
    assert!(f.manager.collect_pending(&a, false).is_none());
    let _waiting_a = queue(&a);
    assert!(f.manager.collect_pending(&b, false).is_none());
    // Once b has built alone, it may lead a union again.
    drop(waiting_b);
    assert!(f.manager.collect_pending(&b, false).is_some());
}

#[test]
fn cargo_settings_affect_the_stamp_even_outside_a_crates_inputs() {
    let args = names(&["cargo", "test", "-p", "a"]);
    let mut tests = product("cargo test {packages}", &["crate-closure"]);
    tests.dir = Some("nested".to_owned());
    let hash = |product: &Product, file: &str, version| {
        crate::build::cargo::product_hash(product, &args, &[], &[(file.to_owned(), oid(version))])
    };
    for file in [
        "rust-toolchain.toml",
        "nested/rust-toolchain",
        ".cargo/config.toml",
        "nested/.cargo/config",
    ] {
        assert_ne!(hash(&tests, file, '1'), hash(&tests, file, '2'));
    }
    let other = "other/.cargo/config.toml";
    let original = hash(&tests, other, '1');
    assert_eq!(original, hash(&tests, other, '2'));
    tests.outputs = names(&["elsewhere"]);
    assert_ne!(original, hash(&tests, other, '1'));
    tests.outputs = names(&["target"]);
    tests.dir = None;
    assert_ne!(original, hash(&tests, other, '1'));
}

#[test]
fn staged_disjoint_requests_run_once_without_waiting_on_another_build() {
    let f = package_fixture("staged-disjoint");
    let who = BuildFor {
        class: Class::Tip,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: Some(Reserve::TipRound),
        sweep_cores: None,
        family: None,
    };
    let requests = vec![
        ("tests".to_owned(), names(&["a"]), who.clone()),
        ("tests".to_owned(), names(&["b"]), who.clone()),
    ];
    let guard = f.manager.stage_pending(&tree(), &requests);
    assert!(matches!(
        f.manager.ensure_for(&tree(), "tests", &names(&["a"]), &who),
        BuildResult::Built { .. }
    ));
    assert_eq!(
        f.manager.ensure_for(&tree(), "tests", &names(&["b"]), &who),
        BuildResult::Current
    );
    drop(guard);
    assert_eq!(
        f.launcher.builds(),
        [names(&["cargo", "test", "--no-run", "-p", "a", "-p", "b"])]
    );
    for packages in [names(&["a"]), names(&["b"]), names(&["a", "b"])] {
        assert!(f.manager.current(&tree(), "tests", &packages));
    }
    assert_eq!(
        f.manager.selected(&tree(), "tests", &names(&["a"])),
        names(&["a"])
    );
    assert_eq!(
        f.manager.selected(&tree(), "tests", &names(&["b"])),
        names(&["b"])
    );
}

#[test]
fn incompatible_staged_requests_stay_separate_and_respect_remembered_failures() {
    let f = package_fixture("staged-different-reserve");
    let tip = BuildFor {
        class: Class::Tip,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: Some(Reserve::TipRound),
        sweep_cores: None,
        family: None,
    };
    let plain = BuildFor {
        reserve: None,
        sweep_cores: None,
        ..tip.clone()
    };
    let _guard = f.manager.stage_pending(
        &tree(),
        &[
            ("tests".to_owned(), names(&["a"]), tip.clone()),
            ("tests".to_owned(), names(&["b"]), plain.clone()),
        ],
    );
    assert!(matches!(
        f.manager.ensure_for(&tree(), "tests", &names(&["a"]), &tip),
        BuildResult::Built { .. }
    ));
    assert!(matches!(
        f.manager
            .ensure_for(&tree(), "tests", &names(&["b"]), &plain),
        BuildResult::Built { .. }
    ));
    assert_eq!(
        f.launcher.builds(),
        [
            names(&["cargo", "test", "--no-run", "-p", "a"]),
            names(&["cargo", "test", "--no-run", "-p", "b"]),
        ]
    );

    let f = package_fixture("staged-remembered-failure");
    f.launcher
        .with(|s| s.fail_with.push_back("b does not compile".into()));
    assert!(matches!(
        f.manager.ensure_for(&tree(), "tests", &names(&["b"]), &tip),
        BuildResult::Failed { .. }
    ));
    let _guard = f.manager.stage_pending(
        &tree(),
        &[
            ("tests".to_owned(), names(&["a"]), tip.clone()),
            ("tests".to_owned(), names(&["b"]), tip.clone()),
        ],
    );
    assert!(matches!(
        f.manager.ensure_for(&tree(), "tests", &names(&["a"]), &tip),
        BuildResult::Built { .. }
    ));
    assert!(matches!(
        f.manager.ensure_for(&tree(), "tests", &names(&["b"]), &tip),
        BuildResult::Failed { .. }
    ));
    assert_eq!(
        f.launcher.builds(),
        [
            names(&["cargo", "test", "--no-run", "-p", "b"]),
            names(&["cargo", "test", "--no-run", "-p", "a"]),
        ]
    );
}

#[test]
fn failed_staged_union_preserves_individual_failure_ownership() {
    let f = package_fixture("staged-failed-union");
    let who = BuildFor {
        class: Class::Tip,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: Some(Reserve::TipRound),
        sweep_cores: None,
        family: None,
    };
    let _guard = f.manager.stage_pending(
        &tree(),
        &[
            ("tests".to_owned(), names(&["a"]), who.clone()),
            ("tests".to_owned(), names(&["b"]), who.clone()),
        ],
    );
    // Combined build fails, owner `a` succeeds alone, then `b` fails alone.
    f.launcher.with(|s| {
        s.fail_with.push_back("b fails in union".into());
    });
    assert!(matches!(
        f.manager.ensure_for(&tree(), "tests", &names(&["a"]), &who),
        BuildResult::Built { .. }
    ));
    f.launcher.with(|s| {
        s.fail_with.push_back("b fails alone".into());
    });
    assert!(matches!(
        f.manager.ensure_for(&tree(), "tests", &names(&["b"]), &who),
        BuildResult::Failed { .. }
    ));
    assert!(f.manager.current(&tree(), "tests", &names(&["a"])));
    assert!(!f.manager.current(&tree(), "tests", &names(&["b"])));
    assert!(!f.manager.current(&tree(), "tests", &names(&["a", "b"])));
    assert_eq!(
        f.launcher.builds(),
        [
            names(&["cargo", "test", "--no-run", "-p", "a", "-p", "b"]),
            names(&["cargo", "test", "--no-run", "-p", "a"]),
            names(&["cargo", "test", "--no-run", "-p", "b"]),
        ]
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
