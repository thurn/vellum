//! The systems this repository's own check families must pass on, read from its manifests.

use super::*;

use ignite_core::manifest::{Family, InputPattern};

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

/// The check manifests lie in Ignite's workspace directory, but no compiler reads them. A landed
/// change to one sent every landing of an Ignite change back to Clippy when its tip moved.
#[test]
fn a_check_manifest_does_not_send_ignite_back_to_clippy() {
    let family = repository_manifest().families["ignite-clippy"]
        .family
        .clone();
    let triggers = family.zero_extra_builds_always_when.iter().flatten();
    let inputs = family.inputs.iter().filter_map(|input| match input {
        InputPattern::Path(path) => Some(path),
        _ => None,
    });
    for patterns in [triggers.collect::<Vec<_>>(), inputs.collect()] {
        let reads = |path: &str| {
            let mut patterns = patterns.iter();
            patterns.any(|pattern| ignite_core::inputs::path_matches(pattern, path))
        };
        for path in [
            "ignite/crates/ignite_core/src/lib.rs",
            "ignite/crates/ignite_sim/Cargo.toml",
            "ignite/Cargo.toml",
            "ignite/Cargo.lock",
            "ignite/clippy.toml",
            "ignite/.cargo/config.toml",
            ".cargo/config.toml",
        ] {
            assert!(reads(path), "{path}: {patterns:?}");
        }
        assert!(!reads("ignite/checks/client.toml"), "{patterns:?}");
    }
}

/// A release train repair on multivac could not name the phone checks: `ignite test` said their
/// family was unavailable under the current policy, because the machine's `families` list had
/// never been given it. A Mac with that list selects a phone check by name, and Linux, which
/// cannot build for the phones, still refuses it.
#[test]
fn a_mac_with_a_family_list_selects_a_phone_check_by_name() {
    let text = ignite_core::test_files::read_to_string("ignite.toml").unwrap();
    let config = Config::parse("ignite.toml", &text).unwrap();
    let mut world = world("", &[], FakeHistory::default());
    let checks = Arc::get_mut(&mut world.checks).unwrap();
    checks.settings.manifest = repository_manifest();
    checks.settings.families = config.machine("multivac").unwrap().families.clone();
    let check = "client-phone-clippy:aarch64-apple-ios";

    checks.settings.os = Os::Macos;
    let (names, _) = crate::checks::named::selectors(checks, &[check], false).unwrap();
    assert_eq!(names, [check]);

    checks.settings.os = Os::Linux;
    assert!(crate::checks::named::selectors(checks, &[check], false).is_err());
}
