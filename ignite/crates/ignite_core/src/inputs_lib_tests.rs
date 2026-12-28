use super::super::tests::graph;
use super::super::{ChangedPaths, InputPattern, resolve, touched, touches};

const FILES: &[&str] = &[
    "ws/Cargo.toml",
    "ws/crates/app/Cargo.toml",
    "ws/crates/app/build.rs",
    "ws/crates/app/src/lib.rs",
    "ws/crates/app/src/cards/failed_test.rs",
    "ws/crates/app/src/contests/one.rs",
    "ws/crates/base/src/lib.rs",
    "ws/crates/core/src/lib.rs",
];

/// Files that only a test, benchmark or example target compiles.
const TESTS: &[&str] = &[
    "ws/crates/app/src/tests.rs",
    "ws/crates/app/src/cards/draw_tests.rs",
    "ws/crates/app/src/cards/tests/deep/one.rs",
    "ws/crates/app/tests/it.rs",
    "ws/crates/core/src/tests/fixture.json",
];

fn owned(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| (*p).to_owned()).collect()
}

fn patterns(list: &[&str]) -> Vec<InputPattern> {
    list.iter()
        .map(|p| InputPattern::from((*p).to_owned()))
        .collect()
}

/// The three functions that read a pattern agree on each file, one at a time.
fn reads(list: &[&str], path: &str) -> bool {
    let (patterns, graph, changed) = (patterns(list), graph(), owned(&[path]));
    let tracked = owned(&[FILES, TESTS].concat());
    let paths = resolve(&patterns, None, &graph, &tracked).unwrap();
    let hashed = paths
        .iter()
        .any(|p| path == p || path.starts_with(&format!("{p}/")));
    let listed = !touched(&patterns, &graph, &changed).unwrap().is_empty();
    let found = touches(&patterns, &graph, &ChangedPaths::new(&changed)).unwrap();
    assert_eq!((hashed, listed), (listed, found), "{list:?} on {path}");
    found
}

/// An edit to a unit test built a program again that compiles no test.
#[test]
fn a_build_reads_every_file_of_its_crates_but_the_test_modules() {
    for path in FILES {
        assert!(reads(&["crate-build:app"], path), "{path}");
    }
    for path in TESTS {
        assert!(!reads(&["crate-build:app"], path), "{path}");
    }
    for path in ["ws/Cargo.lock", "rust-toolchain.toml"] {
        let changed = ChangedPaths::new(&owned(&[path]));
        assert!(touches(&patterns(&["crate-build:app"]), &graph(), &changed).unwrap());
    }
}

/// A build of unit tests names its crates with `crate-lib:`, whatever else reads them.
#[test]
fn a_crate_lib_pattern_still_reads_test_modules() {
    for list in [
        &["crate-lib:app"][..],
        &["crate-build:app", "crate-lib:app"],
        &["crate-lib:app", "crate-build:app"],
    ] {
        for path in TESTS {
            assert_eq!(reads(list, path), path.contains("/src/"), "{path}");
        }
    }
    // `app` is reached only by the build, and `core` and `base` by both.
    let list = ["crate-build:app", "crate-lib:core"];
    assert!(!reads(&list, "ws/crates/app/src/tests.rs"));
    assert!(reads(&list, "ws/crates/core/src/tests/fixture.json"));
}
