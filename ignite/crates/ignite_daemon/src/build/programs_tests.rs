//! Checks run the programs of a product from a snapshot that no later build changes.

use std::process::Command;

use super::*;
use crate::build::programs::{self, PROGRAMS_ENV};

const TOOL: &str = "target/debug/tool";

pub(crate) fn write_tool(tree: &Path, text: &str) {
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

pub(crate) fn tool_contents_for_check(tree: &Path) -> String {
    let _check = programs::enter(vec![hold(tree).unwrap()]);
    read_tool(&told()[0])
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
    assert!(first.exists(), "the previous snapshot stays");
    assert!(second.exists(), "the newest snapshot stays");
    for (version, text) in [('3', "third"), ('4', "fourth"), ('5', "fifth")] {
        assert!(first.exists(), "an earlier snapshot stays");
        write_tool(&f.dir, text);
        f.git.set_object("a", oid(version));
        f.manager.ensure(&tree(), "programs", &[]);
    }
    assert!(!first.exists(), "four newer snapshots exist");
    assert!(second.exists());
}

/// A landing builds its change, then its base, then asks for its unchanged change again.
#[test]
fn a_return_to_the_previous_inputs_restores_their_programs() {
    let f = fixture("programs-previous", false);
    let ask = |version: char, live: &str| {
        write_tool(&f.dir, live);
        f.git.set_object("a", oid(version));
        let built = f.manager.ensure(&tree(), "programs", &[]);
        let _check = programs::enter(vec![hold(&f.dir).unwrap()]);
        (
            matches!(built, BuildResult::Built { .. }),
            read_tool(&told()[0]),
        )
    };
    assert_eq!(ask('2', "change"), (true, "change".into()));
    assert_eq!(ask('3', "base"), (true, "base".into()));
    // Each side stays available while the other is the newest.
    assert_eq!(ask('2', "live"), (false, "change".into()));
    assert_eq!(ask('3', "live"), (false, "base".into()));
    assert_eq!(ask('4', "edited"), (true, "edited".into()));

    // A failed build of other inputs leaves the last good programs for their own inputs only.
    f.launcher.with(|s| s.failing = Some((Some(101), false)));
    f.git.set_object("a", oid('5'));
    let failed = f.manager.ensure(&tree(), "programs", &[]);
    assert!(matches!(failed, BuildResult::Failed { .. }));
    assert!(hold(&f.dir).is_none());
    assert_eq!(ask('4', "live"), (false, "edited".into()));
}

/// Cargo may compile an edit made after its build was planned, so the programs can be newer
/// than the inputs their hash names.
#[test]
fn programs_whose_inputs_changed_during_the_build_are_not_restored() {
    let f = fixture("programs-edited", true);
    let build = |edit: Option<char>| {
        let before = f.launcher.builds().len();
        let manager = Arc::clone(&f.manager);
        let asked = thread::spawn(move || manager.ensure(&tree(), "programs", &[]));
        f.launcher.wait_for(|s| s.active == 1);
        if let Some(edit) = edit {
            f.git.set_object("a", oid(edit));
        }
        f.launcher.release_one();
        assert!(matches!(asked.join().unwrap(), BuildResult::Built { .. }));
        assert_eq!(f.launcher.builds().len(), before + 1);
    };
    write_tool(&f.dir, "either");
    f.git.set_object("a", oid('2'));
    build(Some('3'));
    build(None);
    f.git.set_object("a", oid('2'));
    assert!(!f.manager.current(&tree(), "programs", &[]));
    build(None);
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
    let publish = || programs::publish(&f.dir, "programs", &hash, &names(&[TOOL]), false).unwrap();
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

/// Between two passes of a landing, an edit to a unit test alone built the program again,
/// although its build compiles no test. Anything the program is made of still builds it.
#[test]
fn an_edit_to_a_test_module_keeps_a_program_that_skips_them() {
    let builds = |skips: bool, edited: &[&str]| {
        // Snapshots of programs are remembered by directory, so each case has its own.
        let case = format!("skip-tests-{skips}-{}", edited.join("-").replace('/', "."));
        let f = fixture(&case, false);
        fs::create_dir_all(f.dir.join("checks")).unwrap();
        fs::write(
            f.dir.join("checks/products.toml"),
            format!(
                r#"
[product.programs]
build = "cargo build --profile test -p b --bin tool"
inputs = ["crate-lib:b"]
skips_test_modules = {skips}
outputs = ["target"]
programs = ["target/debug/tool"]
"#
            ),
        )
        .unwrap();
        write_tool(&f.dir, "tool");
        f.git.set_object("b/src/lib.rs", oid('1'));
        f.git.set_object("b/src/tests.rs", oid('1'));
        let built = f.manager.ensure(&tree(), "programs", &[]);
        assert!(matches!(built, BuildResult::Built { .. }), "{built:?}");
        // As in Git, an edit to a file changes the directories above it too.
        for path in edited {
            f.git.set_object(path, oid('2'));
        }
        f.manager.ensure(&tree(), "programs", &[]);
        f.launcher.builds().len()
    };
    let test_edit = ["b/src/tests.rs", "b"];
    assert_eq!(builds(true, &test_edit), 1);
    assert_eq!(builds(false, &test_edit), 2);
    for real in [
        &["b/src/lib.rs", "b"][..],
        &["b/Cargo.toml", "b"],
        // `b` depends on `a`.
        &["a"],
        &["Cargo.toml"],
        &["Cargo.lock"],
        &["b/src/tests.rs", "b/src/lib.rs", "b"],
    ] {
        assert_eq!(builds(true, real), 2, "{real:?}");
    }
}

pub(super) fn integration_fixture(name: &str) -> Fixture {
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

/// A program's build that waits for cores lends its outputs to the tests, which link the same
/// program. The program is not built a second time.
#[test]
fn a_program_waiting_for_cores_uses_the_binary_the_tests_linked_meanwhile() {
    let f = integration_fixture("tests-link-aside");
    write_tool(&f.dir, "stale");
    f.launcher.with(|s| s.cores_busy = true);
    let manager = Arc::clone(&f.manager);
    let program = thread::spawn(move || manager.ensure(&tree(), "programs", &[]));
    f.launcher.wait_for(|s| s.queued == 1);
    f.launcher.with(|s| s.cores_busy = false);
    let manager = Arc::clone(&f.manager);
    let tests = thread::spawn(move || manager.ensure(&tree(), "tests", &names(&["b"])));
    f.launcher.wait_for(|s| s.active == 1);
    write_tool(&f.dir, "integration build");
    f.launcher.release_one();
    assert!(matches!(tests.join().unwrap(), BuildResult::Built { .. }));
    f.launcher.with(|s| s.granted = 1);
    f.launcher.release_one(); // Let a redundant build finish and fail the assertion.
    assert_eq!(program.join().unwrap(), BuildResult::Current);
    assert_eq!(f.launcher.builds().len(), 1);
    let _check = programs::enter(vec![hold(&f.dir).unwrap()]);
    assert_eq!(read_tool(&told()[0]), "integration build");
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

pub(crate) fn train_programs(name: &str) -> (Fixture, TreeId, PathBuf) {
    let f = staged_pair(name, OTHER);
    let path = f.dir.clone();
    (f, tree(), path)
}

pub(super) fn staged_pair(name: &str, other: &str) -> Fixture {
    let f = fixture(name, false);
    fs::create_dir_all(f.dir.join("checks")).unwrap();
    fs::write(
        f.dir.join("checks/products.toml"),
        format!(
            r#"
[product.programs]
build = "cargo build --profile test -p b --lib --bin tool"
inputs = ["crate-lib:b", "docs/**"]
outputs = ["target"]
programs = ["target/debug/tool"]

[product.other]
build = "{other}"
inputs = ["crate-lib:b"]
outputs = ["target"]
programs = ["target/debug/other"]
"#
        ),
    )
    .unwrap();
    write_tool(&f.dir, "tool");
    let exe = format!("other{}", std::env::consts::EXE_SUFFIX);
    fs::write(f.dir.join("target/debug").join(exe), "other").unwrap();
    f
}

fn stage_pair(f: &Fixture) -> ignite_core::traits::PendingGuard {
    let who = ignite_core::traits::BuildFor {
        class: ignite_core::protocol::Class::Land,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: None,
        sweep_cores: None,
        family: None,
    };
    let requests = ["programs", "other"].map(|name| (name.to_owned(), Vec::new(), who.clone()));
    f.manager.stage_pending(&tree(), &requests)
}

pub(super) const OTHER: &str = "cargo build --profile test -p b --lib --bin other";

#[test]
fn a_program_only_adds_a_pending_target_with_matching_inputs_and_flags() {
    for (case, command) in [
        ("alone", OTHER),
        (
            "profile",
            "cargo build --profile dev -p b --lib --bin other",
        ),
        ("edited", OTHER),
    ] {
        let f = staged_pair(case, command);
        let _pending = (case != "alone").then(|| stage_pair(&f));
        if case == "edited" {
            f.git.set_object("b", oid('2'));
        }
        f.manager.ensure(&tree(), "programs", &[]);
        assert_eq!(f.launcher.builds().len(), 1);
        assert!(
            !f.launcher.builds()[0].contains(&"other".to_owned()),
            "{case}"
        );
        assert!(!f.manager.current(&tree(), "other", &[]), "{case}");
    }
}

#[test]
fn failed_combined_programs_retry_alone_without_publishing_the_other() {
    let f = staged_pair("failed-programs", OTHER);
    f.launcher
        .with(|state| state.fail_with.push_back("compile error".into()));
    let _pending = stage_pair(&f);
    let result = f.manager.ensure(&tree(), "programs", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    let calls = f.launcher.builds();
    assert_eq!(calls.len(), 2);
    assert!(calls[0].contains(&"other".to_owned()));
    assert!(!calls[1].contains(&"other".to_owned()));
    assert!(f.manager.current(&tree(), "programs", &[]));
    assert!(!f.manager.current(&tree(), "other", &[]));
    assert!(programs::hold(&f.dir, "other").unwrap().is_none());
    f.manager.ensure(&tree(), "other", &[]);
    assert_eq!(f.launcher.builds().len(), 3);
}

/// Packages `a` and `b` share a workspace. Only `b` depends on `c` in another workspace.
fn workspace_fixture(name: &str) -> Fixture {
    let mut f = fixture(name, false);
    f.launcher.with(|s| {
        s.whole_tree.push_str("b v0.1.0 (/t/b)|\n");
        s.subset_tree.clone_from(&s.whole_tree);
    });
    let package = |name: &str, home: &str, deps: &[&str]| Package {
        name: name.to_owned(),
        dir: format!("{home}/{name}"),
        target_dirs: Vec::new(),
        dep_dirs: names(deps),
        runtime_dep_dirs: names(deps),
        workspace: home.to_owned(),
        root: home.to_owned(),
    };
    let tracked = [
        ".cargo/config.toml",
        "game/Cargo.lock",
        "game/rust-toolchain.toml",
        "game/a/Cargo.toml",
        "game/b/Cargo.toml",
        "linked/Cargo.lock",
        "linked/c/Cargo.toml",
        "other/Cargo.lock",
        "other/d/Cargo.toml",
    ];
    for path in tracked.iter().chain(&["game/a", "game/b", "linked/c"]) {
        f.git.set_object(path, oid('1'));
    }
    let mut manifest = Manifest::default();
    manifest.products.insert(
        "tests".to_owned(),
        Product {
            dir: Some("game".to_owned()),
            ..product("cargo test --no-run {packages}", &["crate-closure"])
        },
    );
    let manager = Arc::get_mut(&mut f.manager).unwrap();
    manager.settings.manifest = manifest.into();
    manager.trees = Arc::new(Workspaces {
        path: f.dir.clone(),
        tracked: names(&tracked),
        graph: CrateGraph {
            packages: vec![
                package("a", "game", &[]),
                package("b", "game", &["linked/c"]),
                package("c", "linked", &[]),
                package("d", "other", &[]),
            ],
            ..CrateGraph::default()
        },
    });
    fs::create_dir_all(f.dir.join("target")).unwrap();
    fs::write(f.dir.join("target/tests"), "binary").unwrap();
    f
}

#[test]
fn a_focused_test_build_stays_current_until_its_dependency_or_toolchain_changes() {
    let f = workspace_fixture("focused-test");
    let packages = names(&["b"]);
    let ensure = || f.manager.ensure(&tree(), "tests", &packages);
    assert!(matches!(ensure(), BuildResult::Built { .. }));
    assert_eq!(f.launcher.builds().len(), 1);
    for (path, rebuilds) in [
        ("game/a", 0),
        ("linked/c", 1),
        ("game/rust-toolchain.toml", 1),
    ] {
        let before = f.launcher.builds().len();
        f.git.set_object(path, oid('2'));
        assert_eq!(
            f.manager.current(&tree(), "tests", &packages),
            rebuilds == 0,
            "{path}"
        );
        ensure();
        assert_eq!(f.launcher.builds().len() - before, rebuilds, "{path}");
    }
}

/// How many builds and feature trees a request for `a` alone starts after the edits.
fn after_edits(name: &str, edited: &[&str]) -> (usize, usize) {
    let f = workspace_fixture(name);
    let pair = f.manager.ensure(&tree(), "tests", &names(&["a", "b"]));
    assert!(matches!(pair, BuildResult::Built { .. }), "{pair:?}");
    f.manager.ensure(&tree(), "tests", &names(&["a"]));
    let before = (f.launcher.builds().len(), f.launcher.tree_runs());
    for path in edited {
        f.git.set_object(path, oid('2'));
        // Git gives the directory that holds an edited file a new ID too.
        if let Some(package) = path.strip_suffix("/Cargo.toml") {
            f.git.set_object(package, oid('2'));
        }
    }
    f.manager.ensure(&tree(), "tests", &names(&["a"]));
    let after = (f.launcher.builds().len(), f.launcher.tree_runs());
    (after.0 - before.0, after.1 - before.1)
}

struct Workspaces {
    path: PathBuf,
    tracked: Vec<String>,
    graph: CrateGraph,
}

impl TreeFacts for Workspaces {
    fn path(&self, _tree: &TreeId) -> Option<PathBuf> {
        Some(self.path.clone())
    }
    fn tracked(&self, _path: &Path) -> Result<Vec<String>> {
        Ok(self.tracked.clone())
    }
    fn crate_graph(
        &self,
        _path: &Path,
        _tracked: &[String],
        _scope: &crate::build::CargoScope,
    ) -> Result<CrateGraph> {
        Ok(self.graph.clone())
    }
}

/// Every manifest of the repository once counted, so a landed commit that gave another workspace
/// a dependency expired the test binaries that a landing's first pass had built.
#[test]
fn only_cargo_files_the_build_can_read_expire_its_packages() {
    for unrelated in ["other/Cargo.lock", "other/d/Cargo.toml"] {
        // With `b` edited too, the build of the pair no longer answers for `a` as a whole.
        for edits in [vec![unrelated], vec![unrelated, "game/b"]] {
            let started = after_edits("cargo-unrelated", &edits);
            assert_eq!(started, (0, 0), "{edits:?}");
        }
    }
    // Its own workspace, one it reaches by a path dependency, and the settings above it.
    for read in [
        "game/Cargo.lock",
        "game/b/Cargo.toml",
        "linked/Cargo.lock",
        "linked/c/Cargo.toml",
        ".cargo/config.toml",
    ] {
        let (builds, trees) = after_edits("cargo-read", &[read]);
        assert_eq!(builds, 1, "{read}");
        assert!(trees > 0, "{read}");
    }
}

/// The tree that built the wanted programs has since failed to build others, so it holds none of
/// its own. An agent's request still runs Cargo, and so does one for programs whose inputs changed
/// during their build.
#[test]
fn a_landing_takes_an_earlier_verified_snapshot_from_another_tree() {
    let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
    for (class, verified, shared) in [
        (Class::Land, true, true),
        (Class::Agent, true, false),
        (Class::Land, false, false),
    ] {
        let (f, first, first_path, second, second_path) = paired_program_trees(true);
        let work = crate::steps::Work {
            class: Some(class),
            ..crate::steps::Work::default()
        };
        let activity = steps.begin(crate::steps::Kind::Verb("land".to_owned()), work);
        let _entered = activity.enter();
        f.set_program_input('3');
        write_tool(&first_path, "wanted");
        f.manager.ensure(&first, "programs", &[]);
        if !verified {
            let all = programs::directory(&first_path).join("programs");
            let name = fs::read_to_string(all.join("latest")).unwrap();
            fs::remove_file(all.join(name).join("verified")).unwrap();
        }
        f.launcher.with(|s| s.failing = Some((Some(101), false)));
        f.set_program_input('4');
        let failed = f.manager.ensure(&first, "programs", &[]);
        assert!(matches!(failed, BuildResult::Failed { .. }));
        f.launcher.with(|s| s.failing = None);

        f.set_program_input('3');
        write_tool(&second_path, "built here");
        let result = f.manager.ensure(&second, "programs", &[]);

        assert_eq!(matches!(result, BuildResult::Current), shared, "{class:?}");
        let ran = tool_contents_for_check(&second_path);
        assert_eq!(ran, if shared { "wanted" } else { "built here" });
        assert_eq!(f.launched_builds(), if shared { 2 } else { 3 });
    }
}

pub(crate) fn paired_program_trees(share: bool) -> (Fixture, TreeId, PathBuf, TreeId, PathBuf) {
    let original = fixture(&format!("paired-program-trees-{share}"), false);
    let first = tree();
    let second = TreeId::new("tree-02").unwrap();
    let first_path = original.dir.join("first");
    let second_path = original.dir.join("second");
    fs::create_dir_all(&second_path).unwrap();
    let fixture = manager_in_trees(
        first.clone(),
        first_path.clone(),
        original.git,
        false,
        Some((second.clone(), second_path.clone())),
        if share {
            ProgramScope::Machine
        } else {
            ProgramScope::Tree
        },
    );
    // Landings compare failures and gate their later passes in landing trees.
    lock(&fixture.landing).extend([first.clone(), second.clone()]);
    (fixture, first, first_path, second, second_path)
}

/// A landing's first pass gated in one tree and then built the base there to compare a failure.
/// Its next pass took another tree and built the unchanged programs a second time.
#[test]
fn a_landing_reuses_the_programs_its_last_pass_built_in_another_tree() {
    use ignite_core::protocol::Class;

    use crate::steps::{Kind, Steps, Work};

    let steps = Steps::new(Arc::new(ignite_core::time::SystemClock));
    let land = steps.begin(
        Kind::Loop("landing".to_owned()),
        Work {
            class: Some(Class::Land),
            ..Work::default()
        },
    );
    for (case, share, landing_tree, shared) in [
        ("landing tree", true, true, true),
        ("a ticket's tree", true, false, false),
        ("programs of one tree", false, true, false),
    ] {
        let (f, first, first_path, second, second_path) = paired_program_trees(share);
        if !landing_tree {
            lock(&f.landing).clear();
        }
        let build = |tree: &TreeId, path: &Path, text: &str| {
            write_tool(path, text);
            let before = f.launched_builds();
            f.manager.ensure(tree, "programs", &[]);
            (f.launched_builds() - before, tool_contents_for_check(path))
        };
        let _land = land.enter();
        for (version, text) in [('2', "change"), ('3', "base")] {
            f.git.set_object("a", oid(version));
            assert_eq!(build(&first, &first_path, text), (1, text.into()));
        }
        f.git.set_object("a", oid('2'));
        let expected = if shared { (0, "change") } else { (1, "again") };
        let (builds, text) = build(&second, &second_path, "again");
        assert_eq!((builds, text.as_str()), expected, "{case}");
        // The program's own source, a dependency and a manifest, which selects features.
        for edited in ["b", "a", "Cargo.toml"] {
            f.git.set_object(edited, oid('4'));
            assert_eq!(
                build(&second, &second_path, edited),
                (1, edited.into()),
                "{case}"
            );
        }
    }
}

#[test]
fn the_store_tells_a_landing_tree_from_a_tickets() {
    let db = ignite_store::local::open_in_memory().unwrap();
    for (id, kind) in [("tree-01", "ticket"), ("landing-01", "landing")] {
        let row = ignite_store::local::rows::Tree {
            id: id.to_owned(),
            path: format!("/trees/{id}"),
            kind: kind.to_owned(),
            state: "free".to_owned(),
            ticket: None,
            session: None,
            branch: None,
            built_commit: None,
            leased_at: None,
            last_used: None,
            owner: None,
            landing_refused_by_freeze: false,
            verifies_staging: false,
        };
        ignite_store::local::trees::upsert(&db, &row).unwrap();
    }
    let trees = crate::build::DirectoryTrees {
        db: Arc::new(std::sync::Mutex::new(db)),
    };
    let landing = |id| trees.is_landing(&TreeId::new(id).unwrap());
    assert!(landing("landing-01"));
    assert!(!landing("tree-01"));
    assert!(!landing("tree-09"));
}

impl Fixture {
    pub(crate) fn launched_builds(&self) -> usize {
        self.launcher.builds().len()
    }

    pub(crate) fn edit_program_input(&self) {
        self.set_program_input('2');
    }

    pub(crate) fn set_program_input(&self, version: char) {
        self.git.set_object("a", oid(version));
    }
}

/// The larger command builds the tool with the same package and dependency as its own build.
pub(crate) fn bundled_programs(name: &str, gated: bool) -> (Fixture, TreeId, PathBuf) {
    let f = fixture(name, gated);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    let tool = manifest.products.get_mut("programs").unwrap();
    tool.inputs = vec![InputPattern::CrateLib("b".into())];
    tool.program_scope = ProgramScope::Machine;
    let mut bundle = tool.clone();
    tool.programs_from = Some("bundle".into());
    bundle.build.push_str(" --bin other");
    bundle.programs.push("target/debug/other".into());
    manifest.products.insert("bundle".into(), bundle);
    f.manager.settings.manifest.set(manifest);
    let path = f.dir.clone();
    write_tool(&path, "original");
    let other = format!("target/debug/other{}", std::env::consts::EXE_SUFFIX);
    fs::write(path.join(other), "other").unwrap();
    (f, tree(), path)
}
