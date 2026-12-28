use std::path::{Path, PathBuf};

use super::*;
use crate::fakes::FakeGit;
use crate::hash::{HashParts, input_hash};
use crate::ids::Oid;

/// `cargo metadata` output for a workspace at `/repo/ws`: `app` depends on `core` normally and
/// on `testkit` only for its tests; `core` depends on `base` and on a registry crate.
const METADATA: &str = r#"{
  "packages": [
    {"name": "app", "manifest_path": "/repo/ws/crates/app/Cargo.toml", "dependencies": [
      {"name": "core", "kind": null, "path": "/repo/ws/crates/core"},
      {"name": "testkit", "kind": "dev", "path": "/repo/ws/crates/testkit"}
    ]},
    {"name": "core", "manifest_path": "/repo/ws/crates/core/Cargo.toml", "dependencies": [
      {"name": "base", "kind": null, "path": "/repo/ws/crates/base"},
      {"name": "serde", "kind": null, "req": "^1"}
    ]},
    {"name": "base", "manifest_path": "/repo/ws/crates/base/Cargo.toml", "dependencies": []},
    {"name": "testkit", "manifest_path": "/repo/ws/crates/testkit/Cargo.toml",
     "dependencies": []},
    {"name": "lonely", "manifest_path": "/repo/ws/crates/lonely/Cargo.toml", "dependencies": []}
  ],
  "workspace_root": "/repo/ws",
  "workspace_members": []
}"#;

pub(super) fn graph() -> CrateGraph {
    let mut graph = CrateGraph::default();
    graph.add_workspace(METADATA, "/repo").unwrap();
    graph
}

fn tracked() -> Vec<String> {
    [
        "rust-toolchain.toml",
        "ws/Cargo.lock",
        "ws/Cargo.toml",
        "ws/crates/app/src/lib.rs",
        "ws/crates/base/src/lib.rs",
        "ws/crates/core/src/lib.rs",
        "ws/crates/lonely/src/lib.rs",
        "ws/crates/testkit/src/lib.rs",
        "web/src/main.ts",
        "web/src/stage/phone.ts",
        "web/shots.json",
        "tools/tests/test_one.py",
        "tools/tests/test_two.py",
        "tools/tests/helper.py",
        "README.md",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect()
}

fn patterns(list: &[&str]) -> Vec<InputPattern> {
    list.iter()
        .map(|p| InputPattern::from((*p).to_owned()))
        .collect()
}

#[test]
fn metadata_gives_relative_dirs_and_workspace_dependencies() {
    let graph = graph();
    let app = graph.package("app").unwrap();
    assert_eq!(app.dir, "ws/crates/app");
    assert_eq!(app.workspace, "ws");
    assert_eq!(app.dep_dirs, ["ws/crates/core", "ws/crates/testkit"]);
    assert_eq!(graph.package("core").unwrap().dep_dirs, ["ws/crates/base"]);
}

#[test]
fn a_package_is_untested_only_when_every_target_says_so() {
    let package = |name: &str, targets: &str| {
        format!(
            r#"{{"name": "{name}", "manifest_path": "/repo/ws/{name}/Cargo.toml",
                "dependencies": [], "targets": [{targets}]}}"#
        )
    };
    let lib = r#"{"src_path": "/repo/ws/a/src/lib.rs", "test": false}"#;
    let test = r#"{"src_path": "/repo/ws/a/tests/a.rs", "test": true}"#;
    let packages = [
        package("library", lib),
        package("both", &format!("{lib}, {test}")),
        package("unknown", ""),
    ]
    .join(",");
    let metadata = format!(r#"{{"packages": [{packages}], "workspace_root": "/repo/ws"}}"#);
    let mut graph = CrateGraph::default();
    graph.add_workspace(&metadata, "/repo").unwrap();
    assert_eq!(graph.untested, BTreeSet::from(["library".to_owned()]));
}

#[test]
fn crate_inputs_include_cargo_configuration_from_package_and_workspace_ancestors() {
    let expected = [
        ".cargo/config.toml",
        "ws/.cargo/config",
        "ws/.cargo/config.toml",
        "ws/crates/.cargo/config",
    ];
    let unrelated = "other/.cargo/config.toml";
    let mut tracked = tracked();
    tracked.extend(expected.map(str::to_owned));
    tracked.push(unrelated.to_owned());
    let graph = graph();
    for pattern in ["crate:core", "crate-lib:core", "crate-closure"] {
        let patterns = patterns(&[pattern]);
        let resolved = resolve(&patterns, Some("core"), &graph, &tracked).unwrap();
        for path in expected.into_iter().chain([unrelated]) {
            let relevant = path != unrelated;
            let changed = vec![path.to_owned()];
            assert_eq!(
                resolved.contains(&changed[0]),
                relevant,
                "{pattern}: {path}"
            );
            assert_eq!(
                !touched(&patterns, &graph, &changed).unwrap().is_empty(),
                relevant,
                "{pattern}: {path}"
            );
            assert_eq!(
                touches(&patterns, &graph, &ChangedPaths::new(&changed)).unwrap(),
                relevant,
                "{pattern}: {path}"
            );
        }
    }
}

#[test]
fn metadata_records_external_target_dirs_for_separate_test_packages() {
    let metadata = r#"{
      "packages": [
        {
          "name": "core",
          "manifest_path": "/repo/ws/crates/core/Cargo.toml",
          "dependencies": [],
          "targets": [
            {"src_path": "/repo/ws/crates/core/src/lib.rs"}
          ]
        },
        {
          "name": "core_unit_tests",
          "manifest_path": "/repo/ws/crates/core_unit_tests/Cargo.toml",
          "dependencies": [],
          "targets": [
            {"src_path": "/repo/ws/crates/core_unit_tests/src/lib.rs"},
            {"src_path": "/repo/ws/crates/core_unit_tests/../core/src/lib.rs"}
          ]
        }
      ],
      "workspace_root": "/repo/ws",
      "workspace_members": []
    }"#;
    let mut graph = CrateGraph::default();
    graph.add_workspace(metadata, "/repo").unwrap();
    let unit = graph.package("core_unit_tests").unwrap();
    assert_eq!(unit.target_dirs, ["ws/crates/core/src"]);
    assert!(unit.contains_path("ws/crates/core/src/mana/tests.rs"));
    let resolved = resolve(
        &patterns(&["crate:core_unit_tests"]),
        None,
        &graph,
        &tracked(),
    )
    .unwrap();
    assert!(resolved.contains(&"ws/crates/core/src".to_owned()));
    let changed = vec!["ws/crates/core/src/mana/tests.rs".to_owned()];
    assert_eq!(
        touched(&patterns(&["crate:core_unit_tests"]), &graph, &changed).unwrap(),
        changed
    );
    assert!(
        touches(
            &patterns(&["crate:core_unit_tests"]),
            &graph,
            &ChangedPaths::new(&changed)
        )
        .unwrap()
    );
}

#[test]
fn a_closure_includes_development_dependencies() {
    assert_eq!(
        closure("app", &graph()).unwrap(),
        ["app", "base", "core", "testkit"]
    );
    assert!(closure("missing", &graph()).is_err());
}

#[test]
fn a_closure_follows_cross_workspace_path_dependencies() {
    let mut graph = graph();
    let other = r#"{
      "packages": [
        {"name": "client_ui", "manifest_path": "/repo/client/crates/client_ui/Cargo.toml", "dependencies": [
          {"name": "core", "kind": null, "path": "/repo/ws/crates/core"},
          {"name": "lonely", "kind": null, "path": "/elsewhere/lonely"},
          {"name": "testkit", "kind": null, "path": "/repo/vendor/testkit"}
        ]},
        {"name": "client_pure", "manifest_path": "/repo/client/crates/client_pure/Cargo.toml", "dependencies": []}
      ],
      "workspace_root": "/repo/client",
      "workspace_members": []
    }"#;
    graph.add_workspace(other, "/repo").unwrap();
    assert_eq!(
        closure("client_ui", &graph).unwrap(),
        ["base", "client_ui", "core"]
    );
    assert_eq!(closure("client_pure", &graph).unwrap(), ["client_pure"]);
    let mut files = tracked();
    files.extend([
        "client/Cargo.toml".to_owned(),
        "client/Cargo.lock".to_owned(),
    ]);
    let paths = resolve(
        &patterns(&["crate-closure"]),
        Some("client_ui"),
        &graph,
        &files,
    )
    .unwrap();
    assert!(paths.contains(&"ws/crates/core".to_owned()));
    assert!(paths.contains(&"ws/Cargo.toml".to_owned()));
    assert!(paths.contains(&"client/Cargo.toml".to_owned()));
}

/// A workspace whose root manifest is at the checkout's root while `resolver.lockfile-path`
/// keeps its lock file in `client/`: the packages' workspace is `client`, where its builds run,
/// and a crate pattern reads both the lock file there and the root manifest.
#[test]
fn a_lock_file_below_the_root_manifest_names_the_workspace() {
    let mut graph = graph();
    let client = r#"{
      "packages": [
        {"name": "client_ui", "manifest_path": "/repo/client/crates/client_ui/Cargo.toml", "dependencies": [
          {"name": "core", "kind": null, "path": "/repo/ws/crates/core"}
        ]}
      ],
      "workspace_root": "/repo",
      "workspace_members": []
    }"#;
    graph
        .add_workspace_at(client, "/repo", Some("client"))
        .unwrap();
    let ui = graph.package("client_ui").unwrap();
    assert_eq!((ui.workspace.as_str(), ui.root.as_str()), ("client", ""));
    let mut files = tracked();
    files.extend(["Cargo.toml".to_owned(), "client/Cargo.lock".to_owned()]);
    let patterns = patterns(&["crate:client_ui"]);
    let paths = resolve(&patterns, None, &graph, &files).unwrap();
    for read in [
        "Cargo.toml",
        "client/Cargo.lock//client_ui",
        "ws/crates/core",
        "ws/Cargo.lock//base",
        "ws/Cargo.lock//core",
    ] {
        assert!(paths.contains(&read.to_owned()), "{read} in {paths:?}");
    }
    let changed = ["Cargo.toml".to_owned(), "client/Cargo.lock".to_owned()];
    assert_eq!(touched(&patterns, &graph, &changed).unwrap(), changed);
}

#[test]
fn crate_closure_adds_package_dirs_the_lock_file_and_the_toolchain() {
    let resolved = resolve(
        &patterns(&["crate-closure"]),
        Some("core"),
        &graph(),
        &tracked(),
    );
    assert_eq!(
        resolved.unwrap(),
        [
            "rust-toolchain.toml",
            "ws/Cargo.lock//base",
            "ws/Cargo.lock//core",
            "ws/Cargo.toml",
            "ws/crates/base",
            "ws/crates/core"
        ]
    );
    let error = resolve(&patterns(&["crate-closure"]), None, &graph(), &tracked()).unwrap_err();
    assert_eq!(error.pattern, "crate-closure");
}

#[test]
fn path_patterns_name_directories_files_and_globs() {
    let resolved = resolve(
        &patterns(&["web/src/**", "web/shots.json", "tools/tests/test_*.py"]),
        None,
        &graph(),
        &tracked(),
    )
    .unwrap();
    assert_eq!(
        resolved,
        [
            "tools/tests/test_one.py",
            "tools/tests/test_two.py",
            "web/shots.json",
            "web/src"
        ]
    );
    let deep = resolve(&patterns(&["**/phone.ts"]), None, &graph(), &tracked()).unwrap();
    assert_eq!(deep, ["web/src/stage/phone.ts"]);
}

#[test]
fn paths_inside_a_named_directory_are_dropped() {
    let resolved = resolve(
        &patterns(&["web/src/main.ts", "web/**", "crate:base", "ws/crates/**"]),
        None,
        &graph(),
        &tracked(),
    )
    .unwrap();
    assert_eq!(
        resolved,
        [
            "rust-toolchain.toml",
            "web",
            "ws/Cargo.lock//base",
            "ws/Cargo.toml",
            "ws/crates"
        ]
    );
}

#[test]
fn a_pattern_that_matches_nothing_is_an_error() {
    for pattern in [
        "web/missing.ts",
        "web/nothing/**",
        "web/*.rs",
        "crate:ghost",
    ] {
        let error = resolve(&patterns(&[pattern]), None, &graph(), &tracked()).unwrap_err();
        assert!(
            error.pattern.contains(pattern.trim_start_matches("crate:")),
            "{error}"
        );
    }
}

#[test]
fn single_segment_wildcards_stay_within_a_segment() {
    assert!(segment_matches("test_*.py", "test_one.py"));
    assert!(segment_matches("*", ""));
    assert!(segment_matches("a*b*c", "aXbYbZc"));
    assert!(segment_matches("?x", "ax"));
    assert!(!segment_matches("test_*.py", "test_one.pyc"));
    assert!(!glob(&["*.py"], &["tools", "a.py"]));
    assert!(glob(&["**", "*.py"], &["tools", "a.py"]));
    assert!(glob(&["tools", "**"], &["tools"]));
}

#[test]
fn the_hash_moves_with_its_inputs_and_not_with_other_files() {
    let git = FakeGit::default();
    for (i, path) in tracked().iter().enumerate() {
        git.set_object(path, Oid::new(format!("{i:040x}")).unwrap());
    }
    for (i, dir) in ["web/src", "ws/crates/base", "ws/crates/core"]
        .iter()
        .enumerate()
    {
        git.set_object(dir, Oid::new(format!("{:040x}", 100 + i)).unwrap());
    }
    let hash_of = |git: &FakeGit| {
        let paths = resolve(
            &patterns(&["crate:core", "web/src/**"]),
            None,
            &graph(),
            &tracked(),
        )
        .unwrap();
        let ids = object_ids(git, Path::new("tree"), &paths).unwrap();
        input_hash(&HashParts {
            inputs: &ids,
            digest: None,
            commands: &[],
            toolchain: "1.93.0",
            platform: None,
        })
    };
    let before = hash_of(&git);
    git.set_object("README.md", Oid::new("f".repeat(40)).unwrap());
    git.set_object(
        "ws/crates/lonely/src/lib.rs",
        Oid::new("e".repeat(40)).unwrap(),
    );
    assert_eq!(hash_of(&git), before, "an unrelated file moved the hash");
    git.set_object("ws/crates/base", Oid::new("d".repeat(40)).unwrap());
    assert_ne!(
        hash_of(&git),
        before,
        "a dependency's tree did not move the hash"
    );
}

#[test]
fn areas_are_packages_or_second_level_directories() {
    let graph = graph();
    assert_eq!(
        area("ws/crates/core/src/lib.rs", &graph),
        Area::Package("core".to_owned())
    );
    assert_eq!(
        area("web/src/stage/phone.ts", &graph),
        Area::Directory("web/src".to_owned())
    );
    assert_eq!(area("ws/Cargo.toml", &graph).to_string(), "ws/");
    assert_eq!(area("README.md", &graph).to_string(), "README.md/");
}

#[test]
fn lint_names_each_pattern_that_matches_nothing() {
    let text = r#"
[family.f]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["p"]
inputs = ["crate-closure", "web/src/**", "web/gone/**", "crate:ghost"]

[family.f.package_inputs]
app = ["web/shots.json", "web/lost.json"]
ghost = ["README.md"]

[product.p]
build = "cargo build"
inputs = ["ws/Cargo.lock", "ws/*.json"]
outputs = ["ws/target"]
"#;
    let manifest = Manifest::from_files(&[(PathBuf::from("f.toml"), text.to_owned())]).unwrap();
    let findings: Vec<String> = lint(&manifest, &graph(), &tracked())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        findings,
        [
            "family.f.inputs[2]: web/gone/**: matches no tracked file",
            "family.f.inputs[3]: crate:ghost: names no workspace package",
            "family.f.package_inputs.app[1]: web/lost.json: matches no tracked file",
            "family.f.package_inputs.ghost: ghost: names no workspace package",
            "product.p.inputs[1]: ws/*.json: matches no tracked file",
        ]
    );
}

#[test]
fn a_crate_pattern_adds_the_workspace_manifest() {
    let resolved = resolve(&patterns(&["crate:lonely"]), None, &graph(), &tracked()).unwrap();
    assert!(resolved.contains(&"ws/Cargo.toml".to_owned()));
}

#[test]
fn a_top_level_file_is_the_same_area_for_scores_and_admission() {
    assert_eq!(
        area("justfile", &graph()),
        Area::Directory("justfile".into())
    );
    assert_eq!(
        crate::admission::area_of("justfile", &[]),
        directory_area("justfile")
    );
}

#[test]
fn touched_names_the_changed_paths_a_pattern_can_read() {
    let changed: Vec<String> = [
        "docs/guide.md",
        "web/src/gone.ts",
        "ws/Cargo.lock",
        "ws/crates/core/src/lib.rs",
        "rust-toolchain.toml",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let touched = |list: &[&str]| touched(&patterns(list), &graph(), &changed).unwrap();
    // A deleted file still counts, though no tracked file is left for it.
    assert_eq!(touched(&["web/src/**"]), ["web/src/gone.ts"]);
    assert_eq!(touched(&["web/*/*.ts"]), ["web/src/gone.ts"]);
    assert_eq!(touched(&["docs"]), ["docs/guide.md"]);
    assert!(touched(&["web/shots.json", "tools/**"]).is_empty());
    // A crate reads its workspace's lock file and the toolchain file above it.
    assert_eq!(
        touched(&["crate:lonely"]),
        ["ws/Cargo.lock", "rust-toolchain.toml"]
    );
    assert_eq!(
        touched(&["crate-closure"]),
        [
            "ws/Cargo.lock",
            "ws/crates/core/src/lib.rs",
            "rust-toolchain.toml"
        ]
    );
    assert!(super::touched(&patterns(&["crate:ghost"]), &graph(), &changed).is_err());
}

/// `cargo metadata` on Windows names paths with backslashes, and git names the checkout with
/// `/`; the workspace is still inside the checkout.
#[test]
fn windows_paths_from_cargo_are_inside_a_checkout_named_with_slashes() {
    let metadata = METADATA
        .replace("/repo/", r"D:\\repo\\")
        .replace("/repo\"", r#"D:\\repo""#);
    let mut windows = CrateGraph::default();
    windows.add_workspace(&metadata, "D:/repo").unwrap();
    assert_eq!(windows.packages.len(), graph().packages.len());
}

/// A check whose digest covers some files of a directory it inherits from a product hashes the
/// directory's other files by the largest paths below it that hold none of them.
#[test]
fn uncovered_splits_a_directory_around_covered_files() {
    let paths: Vec<String> = ["web", "tools/tests", "README.md"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    assert_eq!(
        super::uncovered(&paths, &patterns(&["web/src/stage/*.ts"]), &tracked()),
        [
            "README.md",
            "tools/tests",
            "web/shots.json",
            "web/src/main.ts"
        ]
    );
    assert_eq!(
        super::uncovered(&paths, &patterns(&["README.md", "web/**"]), &tracked()),
        ["tools/tests"],
        "a covered file and a wholly covered directory are dropped"
    );
    assert_eq!(
        super::uncovered(&paths, &patterns(&["crate:core"]), &tracked()),
        paths,
        "crate patterns cover nothing"
    );
    assert_eq!(
        super::uncovered(&[String::new()], &patterns(&["web/**"]), &tracked()),
        ["README.md", "rust-toolchain.toml", "tools", "ws"],
        "the checkout's root is split as well"
    );
}

#[test]
fn closure_lib_excludes_dev_dependencies_and_keeps_build_dependencies() {
    let mut graph = graph();
    let with_build = r#"{
      "packages": [
        {"name": "builder", "manifest_path": "/repo/ws/crates/builder/Cargo.toml", "dependencies": []},
        {"name": "cli", "manifest_path": "/repo/ws/crates/cli/Cargo.toml", "dependencies": [
          {"name": "app", "kind": null, "path": "/repo/ws/crates/app"},
          {"name": "builder", "kind": "build", "path": "/repo/ws/crates/builder"},
          {"name": "lonely", "kind": "dev", "path": "/repo/ws/crates/lonely"}
        ]}
      ],
      "workspace_root": "/repo/ws",
      "workspace_members": []
    }"#;
    graph.add_workspace(with_build, "/repo").unwrap();
    assert_eq!(closure_lib("app", &graph).unwrap(), ["app", "base", "core"]);
    assert_eq!(
        closure_lib("cli", &graph).unwrap(),
        ["app", "base", "builder", "cli", "core"]
    );
    let err = closure_lib("missing", &graph).unwrap_err();
    assert_eq!(err.pattern, "crate-lib:missing");
}

#[test]
fn crate_lib_resolve_and_touched_exclude_non_lib_dirs_and_dev_deps() {
    let mut files = tracked();
    files.extend(
        [
            "ws/crates/app/Cargo.toml",
            "ws/crates/app/src/tests/unit.rs",
            "ws/crates/app/tests/integration.rs",
            "ws/crates/app/benches/perf.rs",
            "ws/crates/app/examples/demo.rs",
            "ws/crates/core/Cargo.toml",
            "ws/crates/core/tests/core_test.rs",
        ]
        .iter()
        .map(|s| (*s).to_owned()),
    );
    let resolved = resolve(&patterns(&["crate-lib:app"]), None, &graph(), &files).unwrap();
    assert_eq!(
        resolved,
        [
            "rust-toolchain.toml",
            "ws/Cargo.lock//app",
            "ws/Cargo.lock//base",
            "ws/Cargo.lock//core",
            "ws/Cargo.toml",
            "ws/crates/app/Cargo.toml",
            "ws/crates/app/src",
            "ws/crates/base",
            "ws/crates/core/Cargo.toml",
            "ws/crates/core/src",
        ]
    );

    let changed: Vec<String> = [
        "ws/crates/app/tests/integration.rs",
        "ws/crates/app/benches/perf.rs",
        "ws/crates/app/examples/demo.rs",
        "ws/crates/core/tests/core_test.rs",
        "ws/crates/testkit/src/lib.rs",
        "ws/crates/app/src/lib.rs",
        "ws/crates/app/src/tests/unit.rs",
        "ws/crates/core/src/lib.rs",
        "ws/Cargo.lock",
        "rust-toolchain.toml",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    assert_eq!(
        touched(&patterns(&["crate-lib:app"]), &graph(), &changed).unwrap(),
        [
            "ws/crates/app/src/lib.rs",
            "ws/crates/app/src/tests/unit.rs",
            "ws/crates/core/src/lib.rs",
            "ws/Cargo.lock",
            "rust-toolchain.toml",
        ]
    );
    assert!(touched(&patterns(&["crate-lib:ghost"]), &graph(), &changed).is_err());

    let manifest_text = r#"
[family.f]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "list"
run = "run {checks}"
inputs = ["crate-lib:app", "crate-lib:ghost"]
"#;
    let manifest =
        Manifest::from_files(&[(PathBuf::from("f.toml"), manifest_text.to_owned())]).unwrap();
    let findings: Vec<String> = lint(&manifest, &graph(), &files)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        findings,
        ["family.f.inputs[1]: crate-lib:ghost: names no workspace package"]
    );
}

/// `cargo metadata` output for one workspace at the checkout's root whose packages sit under
/// two directories, `game/` and `app/`, with `app` depending on `rules`.
const SHARED_METADATA: &str = r#"{
  "packages": [
    {"name": "rules", "manifest_path": "/repo/game/crates/rules/Cargo.toml", "dependencies": []},
    {"name": "search", "manifest_path": "/repo/game/crates/search/Cargo.toml",
     "dependencies": [{"name": "rules", "kind": null, "path": "/repo/game/crates/rules"}]},
    {"name": "app", "manifest_path": "/repo/app/crates/app/Cargo.toml",
     "dependencies": [{"name": "rules", "kind": null, "path": "/repo/game/crates/rules"}]},
    {"name": "shell", "manifest_path": "/repo/app/shell/Cargo.toml", "dependencies": []}
  ],
  "workspace_root": "/repo",
  "workspace_members": []
}"#;

fn names(packages: &[&Package]) -> Vec<String> {
    packages.iter().map(|p| p.name.clone()).collect()
}

#[test]
fn a_directory_of_a_shared_workspace_selects_its_own_packages_and_excludes_the_rest() {
    let mut graph = CrateGraph::default();
    graph.add_workspace(SHARED_METADATA, "/repo").unwrap();
    let game = graph.dir_packages("game");
    assert_eq!(names(&game.members), ["rules", "search"]);
    assert_eq!(game.outside, ["app", "shell"]);
    let app = graph.dir_packages("app/");
    assert_eq!(names(&app.members), ["app", "shell"]);
    assert_eq!(app.outside, ["rules", "search"]);
    let root = graph.dir_packages("");
    assert_eq!(root.members.len(), 4);
    assert!(root.outside.is_empty());
}

#[test]
fn a_workspace_home_selects_its_whole_workspace_as_before() {
    let mut graph = graph();
    graph.add_workspace(SHARED_METADATA, "/repo").unwrap();
    let ws = graph.dir_packages("ws");
    assert_eq!(
        names(&ws.members),
        ["app", "core", "base", "testkit", "lonely"]
    );
    assert!(ws.outside.is_empty());
    assert_eq!(graph.dir_packages("elsewhere/x").members.len(), 0);
    assert_eq!(
        CrateGraph::default().dir_packages("game"),
        DirPackages::default()
    );
}

#[test]
fn outermost_drops_only_what_a_kept_directory_holds() {
    let outermost_of = |paths: &[&str]| outermost(paths.iter().map(|p| (*p).to_owned()).collect());
    // `a-b` and `a.rs` sort between `a` and `a/b`.
    assert_eq!(
        outermost_of(&[
            "a", "a-b", "a-b/c", "a.rs", "a/b", "a/b/c", "ab", "b/c", "b/c/d/e"
        ]),
        ["a", "a-b", "a.rs", "ab", "b/c"]
    );
    assert_eq!(outermost_of(&["", "a", "b/c"]), [""]);
}

thread_local! {
    /// How many directories [`outermost`] has looked for among the paths it kept.
    pub(super) static COMPARED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Every pass of a landing keys its always-run families, whose checks name patterns such as
/// `**/*.rs`. Each matched file was compared with every other one, so a pattern that matched
/// 25,000 files took seconds each time it was resolved, and more with every file added.
#[test]
fn a_pattern_that_names_many_files_costs_a_few_comparisons_a_file() {
    let files = 3_000;
    let tracked: Vec<String> = (0..files)
        .map(|n| format!("cards/set{}/card{n}.rs", n % 50))
        .collect();
    for pattern in ["**/*.rs", "cards/*/*.rs"] {
        let before = COMPARED.get();
        let found = resolve(
            &[InputPattern::from(pattern.to_owned())],
            None,
            &CrateGraph::default(),
            &tracked,
        );
        assert_eq!(found.unwrap().len(), files);
        let compared = COMPARED.get() - before;
        assert!(compared <= 4 * files, "{pattern}: {compared} comparisons");
    }
}

pub(super) const LOCK: &str = r#"version = 4
[[package]]
name = "core"
version = "1.0.0"
dependencies = ["base", "dep 1.0.0"]
[[package]]
name = "base"
version = "1.0.0"
[[package]]
name = "dep"
version = "1.0.0"
source = "registry+one"
checksum = "first"
dependencies = ["leaf"]
[[package]]
name = "leaf"
version = "1.0.0"
source = "registry+one"
checksum = "leaf-hash"
[[package]]
name = "lonely"
version = "1.0.0"
dependencies = ["dep 2.0.0"]
[[package]]
name = "dep"
version = "2.0.0"
source = "registry+one"
checksum = "second"
"#;

#[test]
fn lock_inputs_follow_resolved_edges_at_both_revisions() {
    let git = FakeGit::default();
    let tree = Path::new("tree");
    let base = crate::ids::Commit::new("abcd").unwrap();
    let file = "ws/Cargo.lock";
    let paths = resolve(&patterns(&["crate:core"]), None, &graph(), &tracked()).unwrap();
    for path in &paths {
        git.set_object(lock_file(path).unwrap_or(path), Oid::new("aaaa").unwrap());
    }
    git.set_file(&base, file, LOCK);
    git.set_object_at(&base, file, Oid::new("bbbb").unwrap());
    let old = object_ids_at(&git, tree, &paths, &base).unwrap();
    let now = |text: &str| {
        git.set_worktree_file(file, text);
        object_ids(&git, tree, &paths).unwrap()
    };
    assert_eq!(old, now(&LOCK.replace("second", "unused")));
    assert_eq!(
        old,
        now(&LOCK
            .split("[[package]]\nname = \"lonely\"")
            .next()
            .unwrap()
            .replace("dep 1.0.0", "dep"))
    );
    for text in [
        LOCK.replace("first", "changed"),
        LOCK.replace("leaf-hash", "changed"),
        LOCK.replace("registry+one", "registry+two"),
        LOCK.replace("1.0.0", "1.0.1"),
        LOCK.replace("dep 1.0.0", "dep 2.0.0"),
        LOCK.replace("dep 1.0.0", "dep"),
        LOCK.replace("leaf\"", "gone\"").replacen("gone", "leaf", 1),
        String::from("broken"),
    ] {
        assert_ne!(old, now(&text), "{text}");
    }
    git.set_object("ws/crates/base", Oid::new("cccc").unwrap());
    assert_ne!(old, now(LOCK), "feature edit in a dependency manifest");
    let explicit = resolve(
        &patterns(&["crate:core", "ws/Cargo.lock"]),
        None,
        &graph(),
        &tracked(),
    )
    .unwrap();
    assert!(explicit.contains(&file.to_owned()));
    assert!(explicit.iter().all(|p| lock_file(p).is_none()));
}
