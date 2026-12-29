//! Exercise the layout of the Cargo running the suite, including paths in its log.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::SystemTime;

use super::{Measurement, removed, sweep_superseded, traced_units};
use crate::build::repair;
use crate::cargo_layout;
use crate::trees::seed;

struct Project(PathBuf);

impl Project {
    fn new(name: &str) -> Self {
        let root = ignite_core::test_files::temp_dir().join(name);
        let pkg = root.join("pkg");
        fs::create_dir_all(pkg.join("src")).unwrap();
        fs::create_dir_all(pkg.join("helper/src")).unwrap();
        fs::write(root.join("data"), "outside the workspace").unwrap();
        fs::write(
            pkg.join("Cargo.toml"),
            r#"
[package]
name = "test-pkg"
version = "0.1.0"
edition = "2024"

[lib]
name = "sample"

[dependencies]
helper = { path = "helper" }

[workspace]
"#,
        )
        .unwrap();
        fs::write(
            pkg.join("helper/Cargo.toml"),
            r#"
[package]
name = "helper"
version = "0.1.0"
edition = "2024"

[features]
alt = []
"#,
        )
        .unwrap();
        fs::write(pkg.join("helper/src/lib.rs"), "pub fn f() {}").unwrap();
        let root = ignite_os::paths::canonicalize(root).unwrap();
        let data = root.join("data");
        fs::write(
            pkg.join("src/lib.rs"),
            format!("pub use helper::f;\npub const DATA: &[u8] = include_bytes!({data:?});\n"),
        )
        .unwrap();
        fs::write(
            pkg.join("build.rs"),
            format!(r#"fn main() {{ println!("cargo:rerun-if-changed={{}}", {data:?}); }}"#),
        )
        .unwrap();
        Self(root)
    }

    fn target(&self) -> PathBuf {
        self.0.join("pkg/target")
    }

    fn build(&self, args: &[&str]) -> BTreeSet<PathBuf> {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let output = Command::new(cargo)
            .current_dir(self.0.join("pkg"))
            .args(["build", "--offline", "--target-dir", "target"])
            .args(args)
            .env_remove("CARGO_BUILD_BUILD_DIR")
            .env_remove("RUSTC_WRAPPER")
            .env_remove("RUSTC_WORKSPACE_WRAPPER")
            .env("CARGO_LOG", cargo_layout::FINGERPRINT_LOG)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let log = self.0.join("build.log");
        fs::write(&log, output.stderr).unwrap();
        Measurement::read(&[self.target()], Some(&log))
            .unwrap()
            .fingerprints
    }

    fn unit(&self, package: &str, file: &str) -> PathBuf {
        let folder = self.target().join("debug/build").join(package);
        let matches: Vec<_> = cargo_layout::children(&folder)
            .into_iter()
            .filter(|dir| dir.join("fingerprint").join(file).is_file())
            .collect();
        assert_eq!(matches.len(), 1, "{matches:?}");
        matches.into_iter().next().unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_dependency_feature_change_replaces_only_the_old_build() {
    let project = Project::new("replace");
    let first = project.build(&[]);
    let old = project.unit("test-pkg", "lib-sample");
    let dependency = project.unit("helper", "lib-helper");
    let profile = project.target().join("debug");
    assert_eq!(traced_units(&profile, &first).len(), 4);
    // Don't depend on how finely the filesystem records consecutive builds.
    for file in fs::read_dir(old.join("fingerprint")).unwrap() {
        fs::File::options()
            .write(true)
            .open(file.unwrap().path())
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH)
            .unwrap();
    }
    project.build(&["--features", "helper/alt"]);
    let current = project.build(&["--features", "helper/alt"]);
    assert_eq!(traced_units(&profile, &current).len(), 4);
    assert!(!current.contains(&old.join("fingerprint")));
    assert!(sweep_superseded(&project.target(), &first).0.is_empty());
    sweep_superseded(&project.target(), &current);
    assert!(!old.exists());
    assert!(!dependency.exists());
    for fingerprint in current {
        assert!(fingerprint.is_dir(), "{}", fingerprint.display());
    }
    assert!(project.unit("test-pkg", "lib-sample").join("out").is_dir());
}

#[test]
fn a_metadata_error_clears_the_named_library_in_its_package() {
    let project = Project::new("repair");
    project.build(&[]);
    let unit = project.unit("test-pkg", "lib-sample");
    let metadata = fs::read_dir(unit.join("out"))
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|ext| ext == "rmeta"))
        .unwrap();
    let log = project.0.join("error.log");
    let output = format!(
        "error[E0786]: found invalid metadata files for crate `sample`\n  \
         = note: corrupt metadata encountered in {}\n",
        metadata.display()
    );
    fs::write(&log, output).unwrap();
    assert!(repair::clear_damaged_for_run(&project.0, &[], &log).is_some());
    assert!(!unit.exists());
    assert!(project.unit("helper", "lib-helper").is_dir());
    assert!(
        project
            .unit("test-pkg", "run-build-script-build-script-build")
            .is_dir()
    );
}

#[test]
fn a_seed_rewrites_dependency_and_build_script_paths() {
    let project = Project::new("donor");
    project.build(&[]);
    let unit = project.unit("test-pkg", "lib-sample");
    let script = project.unit("test-pkg", "run-build-script-build-script-build");
    let target = project.target();
    let copy = project.0.with_file_name("longer-copy");
    seed::clone_target(&target, &copy).unwrap();
    let pair = seed::path_pair(&project.0, &copy);
    seed::rewrite_target(&copy, std::slice::from_ref(&pair)).unwrap();
    for path in [
        unit.join("fingerprint/dep-lib-sample"),
        script.join("run/stdout"),
        script.join("run/root-output"),
    ] {
        let original = fs::read(&path).unwrap();
        let dest = copy.join(path.strip_prefix(&target).unwrap());
        let rewritten = fs::read(&dest).unwrap();
        assert!(original.windows(pair.0.len()).any(|w| w == pair.0));
        assert!(rewritten.windows(pair.1.len()).any(|w| w == pair.1));
        assert!(!rewritten.windows(pair.0.len()).any(|w| w == pair.0));
        assert_eq!(
            fs::metadata(path).unwrap().modified().unwrap(),
            fs::metadata(dest).unwrap().modified().unwrap()
        );
    }
    fs::remove_dir_all(copy).unwrap();
}

#[test]
fn reused_profiles_discard_the_previous_cargos_programs() {
    let project = Project::new("reuse");
    project.build(&[]);
    let unit = project.unit("test-pkg", "lib-sample");
    let target = project.target();
    let profile = target.join("debug");
    for dir in ["deps", ".fingerprint"] {
        let legacy = profile.join(dir);
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("old"), "stale").unwrap();
    }
    assert!(removed::sweep_removed(&[target]).unwrap());
    assert!(!profile.join("deps").exists());
    assert!(!profile.join(".fingerprint").exists());
    assert!(unit.join("out").is_dir());
}
