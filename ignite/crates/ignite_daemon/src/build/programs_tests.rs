//! Checks run the programs of a product from a snapshot that no later build changes.

use std::process::Command;

use super::*;
use crate::build::programs::{self, PROGRAMS_ENV};

const TOOL: &str = "target/debug/tool";

fn write_tool(tree: &Path, text: &str) {
    let live = tree.join(format!("{TOOL}{}", std::env::consts::EXE_SUFFIX));
    fs::create_dir_all(live.parent().unwrap()).unwrap();
    // As Cargo does, put a new file in the old one's place.
    let _ = fs::remove_file(&live);
    fs::write(live, text).unwrap();
}

/// The snapshot directories commands started by this thread are told of.
fn told() -> Vec<PathBuf> {
    programs::variable().map_or_else(Vec::new, |(name, list)| {
        assert_eq!(name, PROGRAMS_ENV);
        std::env::split_paths(&list).collect()
    })
}

fn read_tool(snapshot: &Path) -> String {
    fs::read_to_string(snapshot.join(format!("{TOOL}{}", std::env::consts::EXE_SUFFIX))).unwrap()
}

fn hold(tree: &Path) -> Option<programs::Snapshot> {
    programs::hold(tree, "programs").unwrap()
}

/// On December 24, 2026, a check that ran one product's programs kept another product of the
/// same directory from building until it ended, for up to 42 minutes.
#[test]
fn a_build_starts_while_a_check_runs_another_products_programs() {
    let f = fixture("programs-held", false);
    write_tool(&f.dir, "first");
    assert!(matches!(
        f.manager.ensure(&tree(), "programs", &[]),
        BuildResult::Built { .. }
    ));
    let check = programs::enter(vec![hold(&f.dir).unwrap()]);
    let first = told().remove(0);

    // Neither build waits, though the check still runs.
    let other = f.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert!(matches!(other, BuildResult::Built { .. }));
    write_tool(&f.dir, "second");
    f.git.set_object("a", oid('2'));
    let again = f.manager.ensure(&tree(), "programs", &[]);
    assert!(matches!(again, BuildResult::Built { .. }));

    assert_eq!(read_tool(&first), "first");
    let next = programs::enter(vec![hold(&f.dir).unwrap()]);
    let second = told().remove(0);
    assert_eq!(read_tool(&second), "second");
    drop(next);
    assert_eq!(told(), std::slice::from_ref(&first));
    drop(check);
    assert!(told().is_empty());
    assert!(
        !first.exists(),
        "a newer snapshot exists and nothing holds it"
    );
    assert!(second.exists(), "the newest snapshot stays");
}

/// A failed build leaves no snapshot that could pass for its result.
#[test]
fn a_failed_build_leaves_no_newest_snapshot() {
    let f = fixture("programs-failed", false);
    write_tool(&f.dir, "first");
    f.manager.ensure(&tree(), "programs", &[]);
    assert!(hold(&f.dir).is_some());
    f.git.set_object("a", oid('2'));
    f.launcher.with(|s| s.failing = Some((Some(101), false)));
    let failed = f.manager.ensure(&tree(), "programs", &[]);
    assert!(matches!(failed, BuildResult::Failed { .. }));
    assert!(hold(&f.dir).is_none());
}

/// The supervisor of a command that outlives the daemon keeps the command's snapshot.
#[test]
fn a_supervisor_keeps_the_snapshot_after_the_daemon_lets_go() {
    let f = fixture("programs-supervised", false);
    let hash = hash_of(&[], &[]);
    let publish = || programs::publish(&f.dir, "programs", &hash, &names(&[TOOL])).unwrap();
    write_tool(&f.dir, "first");
    publish();
    let daemon = programs::enter(vec![hold(&f.dir).unwrap()]);
    let first = told().remove(0);
    let supervisor = programs::share(&[programs::variable().unwrap()]);
    assert_eq!(supervisor.len(), 1);
    drop(daemon);
    write_tool(&f.dir, "second");
    publish();
    assert_eq!(read_tool(&first), "first");
    drop(supervisor);
    publish();
    assert!(!first.exists());
}

/// The rule that lets a snapshot be a hard link where the file system cannot clone: Cargo and
/// the linker put a new file in a program's place and never write into the old one.
#[test]
fn a_real_rebuild_leaves_the_bytes_of_an_older_snapshot() {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("programs-rebuild-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"tool\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[workspace]\n",
    )
    .unwrap();
    let build = |text: &str| {
        let main = format!("fn main() {{ println!(\"{text}\"); }}\n");
        fs::write(dir.join("src/main.rs"), main).unwrap();
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let built = Command::new(cargo)
            .args(["build", "--offline", "--target-dir", "target"])
            .current_dir(&dir)
            .env_remove("CARGO_BUILD_BUILD_DIR")
            .env_remove("RUSTC_WRAPPER")
            .env_remove("RUSTC_WORKSPACE_WRAPPER")
            .output()
            .unwrap();
        assert!(built.status.success(), "{built:?}");
    };
    let live = dir.join(format!("{TOOL}{}", std::env::consts::EXE_SUFFIX));
    build("first");
    let bytes = fs::read(&live).unwrap();
    let modified = fs::metadata(&live).unwrap().modified().unwrap();
    let copies = [true, false].map(|clones| {
        let to = dir.join(format!("copy-{clones}{}", std::env::consts::EXE_SUFFIX));
        programs::copy(&live, &to, clones).unwrap();
        to
    });
    build("other");
    assert_ne!(fs::read(&live).unwrap(), bytes);
    for copy in copies {
        assert_eq!(fs::read(&copy).unwrap(), bytes, "{}", copy.display());
        assert_eq!(fs::metadata(&copy).unwrap().modified().unwrap(), modified);
        let said = Command::new(&copy).output().unwrap().stdout;
        assert_eq!(String::from_utf8(said).unwrap().trim(), "first");
    }
    fs::remove_dir_all(&dir).unwrap();
}

fn integration_fixture(name: &str) -> Fixture {
    let f = fixture(name, true);
    fs::create_dir_all(f.dir.join("checks")).unwrap();
    fs::write(
        f.dir.join("checks/products.toml"),
        r#"
[product.tests]
build = "cargo nextest run --no-run --locked --cargo-quiet {packages}"
inputs = ["crate-closure"]
outputs = ["target", "out"]
test_programs = { programs = "b" }

[product.programs]
build = "cargo build --profile test -p b --lib --bin tool"
inputs = ["crate-lib:b"]
outputs = ["target", "out"]
used_outputs = ["target"]
programs = ["target/debug/tool"]
"#,
    )
    .unwrap();
    f
}

#[test]
fn a_queued_program_uses_the_binary_linked_for_integration_tests() {
    let f = integration_fixture("tests-link-program");
    write_tool(&f.dir, "stale");
    let manager = Arc::clone(&f.manager);
    let tests = thread::spawn(move || manager.ensure(&tree(), "tests", &names(&["b"])));
    f.launcher.wait_for(|s| s.active == 1);
    let manager = Arc::clone(&f.manager);
    let program = thread::spawn(move || manager.ensure(&tree(), "programs", &[]));
    until_waiting(&f.manager, (0, 1));
    write_tool(&f.dir, "integration build");
    f.launcher.release_one();
    f.launcher.release_one(); // Let a redundant build finish and fail the assertion.
    assert!(matches!(tests.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(program.join().unwrap(), BuildResult::Current);
    assert_eq!(f.launcher.builds().len(), 1);
    assert!(f.manager.current(&tree(), "programs", &[]));
    write_tool(&f.dir, "later replacement");
    let _check = programs::enter(vec![hold(&f.dir).unwrap()]);
    assert_eq!(read_tool(&told()[0]), "integration build");

    f.git.set_object("b", oid('2'));
    assert!(!f.manager.current(&tree(), "programs", &[]));
}

#[test]
fn only_a_successful_build_that_replaces_the_selected_program_can_supply_it() {
    for (name, packages, replace, fail, current) in [
        ("whole", &[][..], true, false, true),
        ("unrelated", &["a"][..], true, false, false),
        ("stale", &["b"][..], false, false, false),
        ("failure", &["b"][..], true, true, false),
    ] {
        let f = integration_fixture(&format!("test-program-{name}"));
        write_tool(&f.dir, "old binary");
        if fail {
            f.launcher.with(|s| s.failing = Some((Some(101), false)));
        }
        let manager = Arc::clone(&f.manager);
        let tests = thread::spawn(move || manager.ensure(&tree(), "tests", &names(packages)));
        f.launcher.wait_for(|s| s.active == 1);
        if replace {
            write_tool(&f.dir, "linked");
        }
        f.launcher.release_one();
        let result = tests.join().unwrap();
        assert_eq!(matches!(result, BuildResult::Built { .. }), !fail, "{name}");
        assert_eq!(
            f.manager.current(&tree(), "programs", &[]),
            current,
            "{name}"
        );
        assert_eq!(hold(&f.dir).is_some(), current, "{name}");
    }
}
