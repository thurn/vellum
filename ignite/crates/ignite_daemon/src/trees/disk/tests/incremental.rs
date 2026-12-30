//! Which incremental caches and sessions a cleanup deletes first, over caches written by hand.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::{fs, io};

use super::super::{CleanupMode, Eviction, Known, Size, reclaim};
use super::{DEV, FINGERPRINT_SCANS, Target, set_dir_modified};

pub(super) fn clean<E: From<io::Error>>(
    dirs: &[PathBuf],
    ceiling: u64,
    used: &BTreeSet<PathBuf>,
    size: Size,
    mode: CleanupMode,
    before_invalidate: impl FnMut() -> Result<(), E>,
    log: impl FnMut(&'static str, u64),
) -> Result<(), E> {
    let before = size.measure(dirs)?;
    super::super::clean(
        dirs,
        (before, ceiling),
        used,
        size,
        mode,
        before_invalidate,
        log,
    )
}

#[test]
fn reclaim_scans_each_fingerprint_once_and_keeps_live_dependencies() {
    let t = Target::new();
    t.unit("dep-aaaa", "lib-dep", 1, DEV, &[]);
    t.unit_at("core-aaaa", "lib-core", 11, DEV, &[("dep", 1)], 500);
    t.unit_at("core-bbbb", "lib-core", 12, DEV, &[("dep", 1)], 1500);
    t.unit_at("app-aaaa", "bin-app", 21, DEV, &[("core", 11)], 600);
    t.unit_at("app-bbbb", "bin-app", 22, DEV, &[("core", 12)], 1600);
    let cache = t.profile().join("incremental/app-bbbb/work");
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    fs::write(&cache, "live cache").unwrap();

    FINGERPRINT_SCANS.set(0);
    let mut passes = Vec::new();
    let reclaimed = reclaim(
        std::slice::from_ref(&t.0),
        1,
        &BTreeSet::new(),
        Size::Logical,
        Eviction::Largest,
        &mut Known::default(),
        |stage, bytes| passes.push((stage, bytes)),
    )
    .unwrap();

    assert!(reclaimed > 1);
    assert_eq!(passes, [("replaced objects and builds", reclaimed)]);
    for name in ["app-aaaa", "core-aaaa"] {
        assert!(!t.has(name), "{name} was kept");
        assert!(!t.profile().join(format!("deps/lib{name}.rlib")).exists());
    }
    for name in ["app-bbbb", "core-bbbb", "dep-aaaa"] {
        assert!(t.has(name), "{name} was removed");
        assert!(t.profile().join(format!("deps/lib{name}.rlib")).is_file());
    }
    assert!(cache.is_file());
    assert_eq!(FINGERPRINT_SCANS.get(), 5);
}

/// Under disk pressure, a container's cleanup used to delete the caches of the crates compiled
/// longest ago, which the next build of a check compiled again from scratch, while each cache
/// still held the session that its last compile had replaced.
#[test]
fn cleanup_deletes_replaced_incremental_sessions_before_any_whole_cache() {
    let target = Target::new();
    let incremental = target.profile().join("incremental");
    // `zz` is the older time although it sorts last as text: base-36 times grow in length.
    let files = [
        ("one-aaaa/s-zz-r1-h1/query-cache.bin", 100),
        ("one-aaaa/s-zz-r1.lock", 0),
        ("one-aaaa/s-100-r2-h2/query-cache.bin", 100),
        ("one-aaaa/s-100-r2.lock", 0),
        // A compile that was cut off: `clear_if_suspect` looks for this session.
        ("two-bbbb/s-101-r3-h3/query-cache.bin", 100),
        ("two-bbbb/s-102-r4-working/query-cache.bin", 100),
    ];
    for (rel, len) in files {
        let path = incremental.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![b'x'; len]).unwrap();
    }
    let dirs = std::slice::from_ref(&target.0);
    let expect_kept = |stages: &[(&str, u64)]| {
        assert_eq!(stages, [("replaced incremental sessions", 100)]);
        for (rel, _) in &files[..2] {
            assert!(!incremental.join(rel).exists(), "{rel} was kept");
        }
        for (rel, _) in &files[2..] {
            assert!(incremental.join(rel).exists(), "{rel} was deleted");
        }
    };

    let mut stages = Vec::new();
    clean(
        dirs,
        300,
        &BTreeSet::new(),
        Size::Logical,
        CleanupMode::Headroom { keep: 0 },
        || -> io::Result<()> { panic!("deleting old sessions invalidated recorded builds") },
        |stage, bytes| stages.push((stage, bytes)),
    )
    .unwrap();
    expect_kept(&stages);

    // Making room for one build deletes the same session first.
    let old = incremental.join(files[0].0);
    fs::create_dir_all(old.parent().unwrap()).unwrap();
    fs::write(old, vec![b'x'; 100]).unwrap();
    let mut stages = Vec::new();
    let freed = reclaim(
        dirs,
        50,
        &BTreeSet::new(),
        Size::Logical,
        Eviction::Oldest,
        &mut Known::default(),
        |stage, bytes| {
            stages.push((stage, bytes));
        },
    )
    .unwrap();
    assert_eq!(freed, 100);
    expect_kept(&stages);
}

#[cfg(unix)]
#[test]
fn a_hard_linked_file_counts_once_in_the_logical_size() {
    let target = Target::new();
    let old = target.profile().join("incremental/one-aaaa/s-1-r1-h1");
    let new = target.profile().join("incremental/one-aaaa/s-2-r2-h2");
    for dir in [&old, &new] {
        fs::create_dir_all(dir).unwrap();
    }
    fs::write(old.join("unit.o"), [b'x'; 100]).unwrap();
    fs::hard_link(old.join("unit.o"), new.join("unit.o")).unwrap();
    let size = Size::Logical
        .measure(std::slice::from_ref(&target.0))
        .unwrap();
    assert_eq!(size, 100);
}

/// A container's check builds several products in turn. When cleanup deleted the caches used
/// longest ago, those were the ones the next build needed, so a second `client-boundary` build
/// started without any.
#[test]
fn a_container_deletes_its_largest_incremental_caches_and_keeps_older_small_ones() {
    let target = Target::new();
    let incremental = target.profile().join("incremental");
    for (name, age, bytes) in [
        ("old-aaaa", 1, 50),
        ("big-bbbb", 2, 200),
        ("new-cccc", 3, 50),
    ] {
        let session = incremental.join(name).join("s-1-r-h");
        fs::create_dir_all(&session).unwrap();
        fs::write(session.join("query-cache.bin"), vec![b'x'; bytes]).unwrap();
        for dir in [session, incremental.join(name)] {
            set_dir_modified(&dir, age);
        }
    }
    let mut stages = Vec::new();
    clean(
        std::slice::from_ref(&target.0),
        250,
        &BTreeSet::new(),
        Size::Logical,
        CleanupMode::Headroom { keep: 0 },
        || -> io::Result<()> { panic!("trimming incremental caches invalidated recorded builds") },
        |stage, bytes| stages.push((stage, bytes)),
    )
    .unwrap();
    assert_eq!(stages, [("incremental caches", 200)]);
    assert!(incremental.join("old-aaaa").exists());
    assert!(!incremental.join("big-bbbb").exists());
    assert!(incremental.join("new-cccc").exists());
}

#[test]
fn headroom_mode_cleans_down_to_the_exact_target_without_extra_margin() {
    let t = Target::new();
    let target = t.0.clone();
    let profile = t.profile();
    for (rel, len) in [
        ("deps/libpkg-aaaa.rlib", 100),
        ("incremental/old-aaaa/s-session/query-cache.bin", 50),
        ("incremental/new-bbbb/s-session/query-cache.bin", 50),
    ] {
        let path = profile.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![b'x'; len]).unwrap();
    }

    let mut stages = Vec::new();
    clean(
        std::slice::from_ref(&target),
        150,
        &BTreeSet::new(),
        Size::Logical,
        CleanupMode::Headroom { keep: 150 },
        || -> io::Result<()> { panic!("trimming incremental caches invalidated recorded builds") },
        |stage, bytes| stages.push((stage, bytes)),
    )
    .unwrap();
    assert_eq!(stages, [("incremental caches", 50)]);
    assert_eq!(Size::Logical.measure(&[target]).unwrap(), 150);
}
