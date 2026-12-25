//! Checks over Ignite's own source tree and the manifests it ships with.

use std::fs;
use std::path::{Path, PathBuf};

use ignite_core::manifest::{Manifest, NativeTier, Stage};

fn workspace() -> PathBuf {
    ignite_core::test_files::root().unwrap().join("ignite")
}

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// Ignite's code names nothing of the repository it serves: everything specific to it comes
/// from the configuration and the manifests. The name is assembled here so this file passes.
#[test]
fn no_source_file_names_the_repository() {
    let name = ["ber", "yl"].concat();
    let mut files = Vec::new();
    // Opening the folder through the helper makes its whole tree an input of this test.
    ignite_core::test_files::read_dir("ignite/crates").unwrap();
    files_under(&workspace().join("crates"), &mut files);
    let offenders: Vec<_> = files
        .iter()
        .filter(|path| {
            fs::read(path).is_ok_and(|bytes| {
                String::from_utf8_lossy(&bytes)
                    .to_lowercase()
                    .contains(&name)
            })
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "these files name the repository: {offenders:?}"
    );
}

/// The manifests in `ignite/checks/`, read together.
fn manifests() -> Manifest {
    let mut files = Vec::new();
    for entry in ignite_core::test_files::read_dir("ignite/checks").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "toml") {
            let text = fs::read_to_string(&path).unwrap();
            files.push((path, text));
        }
    }
    Manifest::from_files(&files).unwrap_or_else(|error| panic!("{error}"))
}

/// Every manifest in `ignite/checks/` parses, and together they are consistent.
#[test]
fn every_check_manifest_parses() {
    manifests();
}

/// A change that does not compile must be found before `master` moves. So each build family that
/// has no schedule of its own runs in the landing gate or on the candidate, never later, and a
/// path that takes a family out of the always set (`always_unless`) puts another build family of
/// the candidate in it, whose `always_when` names the same path.
#[test]
fn every_build_family_is_required_by_the_candidate_and_skipped_only_when_another_runs() {
    let mut manifest = manifests();
    manifest.apply_gate_policy(true);
    let required: Vec<_> = manifest
        .families
        .iter()
        .filter(|(_, declared)| {
            declared.family.builds && declared.family.native_tier != NativeTier::Scheduled
        })
        .collect();
    for (name, declared) in &required {
        let stage = declared.family.stage;
        assert!(matches!(stage, Stage::Gate | Stage::Candidate), "{name}");
    }
    for (name, declared) in &manifest.families {
        for path in &declared.family.always_unless {
            let covered = required.iter().any(|(other, covering)| {
                let covering = &covering.family;
                *other != name && covering.always && covering.always_when.contains(path)
            });
            assert!(
                covered,
                "{name} skips {path}, which no other build family requires"
            );
        }
    }
}

/// The Python families read only the Python projects, so a landing that changes neither runs
/// none of them, and one that changes either still starts `pyre` early.
#[test]
fn the_python_families_block_only_changes_to_what_they_read() {
    let mut manifest = manifests();
    manifest.apply_gate_policy(true);
    for name in ["black", "pyre"] {
        let family = &manifest.families[name].family;
        let runs = |path: &str| family.always_for(&[path.to_owned()]);
        assert!(!runs("engine/crates/vellum_kernel/src/lib.rs"), "{name}");
        assert!(runs("tools/src/vellum_tools/draft.py"), "{name}");
        assert!(runs("efficiency/tests/test_x.py"), "{name}");
        assert!(runs("ignite/checks/python.toml"), "{name}");
    }
    assert!(manifest.families["pyre"].family.early);
}

/// `listing_excludes` lets a gate skip a listing without running its filterset, so the two must
/// name the same packages: a filterset that leaves whole packages out writes them first, as
/// `!(package(a)|package(b))`.
#[test]
fn listing_excludes_names_the_packages_each_filterset_leaves_out() {
    for (name, declared) in &manifests().families {
        let family = &declared.family;
        let list = family.list.as_deref().unwrap_or_default();
        let left_out: Vec<&str> = list
            .split_once(" -E !(package(")
            .and_then(|(_, rest)| rest.split_once("))"))
            .map(|(group, _)| group.split(")|package(").collect())
            .unwrap_or_default();
        assert_eq!(family.listing_excludes, left_out, "{name}");
    }
}
