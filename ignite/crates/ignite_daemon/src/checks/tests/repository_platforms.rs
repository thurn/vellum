//! The systems this repository's own check families must pass on, read from its manifests.

use super::*;

use ignite_core::manifest::Family;

pub(super) fn repository_manifest() -> Manifest {
    let dir = Path::new("ignite/checks");
    let files: Vec<(PathBuf, String)> = ignite_core::test_files::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|file| Path::new(file).extension().is_some_and(|ext| ext == "toml"))
        .map(|file| {
            let path = dir.join(file);
            let text = ignite_core::test_files::read_to_string(&path).unwrap();
            (path, text)
        })
        .collect();
    Manifest::from_files(&files).unwrap()
}

fn repository_family(name: &str) -> Family {
    repository_manifest().families[name].family.clone()
}

/// A Linux cloud session once landed a test of Ignite that failed on every Mac: one pass of the
/// `ignite` family on any system answered for all of them, so tip verification had nothing left
/// to run. A check with the family's platforms that passed on Linux must still run on macOS,
/// and tip verification must hold `master` for that run.
#[test]
fn a_linux_pass_of_the_ignite_family_leaves_its_macos_checks_to_run() {
    let family = repository_family("ignite");
    assert_eq!(family.required_platforms(), [Os::Macos]);
    let manifest = format!(
        "[family.ignite]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = {}\n\
         defer_platforms = {}\nlist = \"lister\"\nrun = \"runner {{checks}}\"\n\
         inputs = [\"src\"]\n",
        serde_json::to_string(&family.platforms).unwrap(),
        serde_json::to_string(&family.defer_platforms).unwrap(),
    );
    let mut world = world(&manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"ignite:a\"}\n".to_owned();
    let mut run_on = |os| {
        Arc::get_mut(&mut world.checks).unwrap().settings.os = os;
        run(&world, &["ignite:a"])
    };

    let linux = run_on(Os::Linux);
    assert_eq!((linux.ran, linux.from_cache), (1, 0), "{linux:?}");
    let macos = run_on(Os::Macos);
    assert_eq!((macos.ran, macos.from_cache), (1, 0), "{macos:?}");
}

#[test]
fn the_ignite_clippy_adapter_only_locks_its_own_cargo_target() {
    use crate::checks::products::Access;
    let mut world = world("", &[], FakeHistory::default());
    let checks = Arc::get_mut(&mut world.checks).unwrap();
    let manifest = repository_manifest();
    let family = manifest.families["ignite-clippy"].family.clone();
    let adapter_outputs = family.adapter_outputs.clone();
    assert_eq!(adapter_outputs, ["ignite/target/clippy"]);
    for product in ["ignite-tests", "ignite-platform-tests"] {
        assert!(
            manifest.products[product]
                .outputs
                .iter()
                .all(|output| !crate::build::outputs_overlap(output, &adapter_outputs[0]))
        );
    }
    checks.settings.manifest = manifest;
    let access = checks.product_access(&world.ctx.config.checks, &family, &family.needs);
    let own = Access::Write {
        directories: Some(adapter_outputs.clone()),
        gives_back: vec![(adapter_outputs[0].clone(), adapter_outputs)],
        programs: Vec::new(),
    };
    assert!(access == own);
}
