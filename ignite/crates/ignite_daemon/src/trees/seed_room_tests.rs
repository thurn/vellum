//! Tests of an unpack onto a disk that the checkout's own build outputs nearly fill.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use ignite_core::ids::TreeId;
use ignite_git::refs;

use super::super::repack::tests::local_pack;
use super::super::{Outcome, recorded};
use crate::trees::tests::Fixture;
use crate::trees::{CHECKOUT_TREE, command_lock};

const REQUIRED: &str = "a.txt";

/// A checkout that holds a build of its own with an incremental cache, and a mirror whose pack
/// of the checked-out commit needs 4 GB and 4 KB.
struct Worked {
    fixture: Fixture,
    tree: TreeId,
    url: String,
    mirror: PathBuf,
    cache: PathBuf,
    library: PathBuf,
}

fn worked() -> Worked {
    let fixture = Fixture::checkout_only(2);
    let checkout = &fixture.repo;
    let head = refs::head(checkout).unwrap();
    let mirror = checkout.with_file_name("mirror");
    let url = local_pack(&mirror, &head, checkout);
    let debug = checkout.join("out/debug");
    let cache = debug.join("incremental/app-1/s-1-a-b/work");
    let library = debug.join("deps/libapp.rlib");
    for file in [&cache, &library, &debug.join(".fingerprint/app-1/lib-app")] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "own").unwrap();
    }
    Worked {
        tree: TreeId::new(CHECKOUT_TREE).unwrap(),
        fixture,
        url,
        mirror,
        cache,
        library,
    }
}

impl Worked {
    fn unpack(&self, free: &dyn Fn(&Path) -> Option<u64>) -> Result<Outcome, String> {
        let required = [REQUIRED.to_owned()];
        self.fixture
            .trees
            .unpack_cloud_pack_with(&self.tree, &self.url, &required, None, free)
    }

    /// The checkout still has its build, says so, and lets the next command use it.
    fn assert_keeps_its_build(&self) {
        assert_eq!(fs::read_to_string(&self.library).unwrap(), "own");
        let required = [REQUIRED.to_owned()];
        assert!(self.fixture.trees.has_build_outputs(&self.tree, &required));
        assert_eq!(recorded(&self.fixture.repo), None);
        command_lock(&self.fixture.repo)
            .unwrap()
            .try_lock_shared()
            .unwrap();
    }

    fn part(&self) -> PathBuf {
        fs::read_dir(&self.mirror)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.to_string_lossy().ends_with(".part-00"))
            .unwrap()
    }
}

#[test]
fn retry_reuses_the_restore_until_its_inputs_change() {
    let worked = worked();
    let steps = crate::steps::Steps::new(std::sync::Arc::new(ignite_core::fakes::FakeClock::new(
        ignite_core::time::Timestamp::from_millis(0),
    )));
    let start = steps.begin(
        crate::steps::Kind::Verb("start".into()),
        crate::steps::Work::default(),
    );
    let progress = start.subscribe();
    let _entered = start.enter();

    let first = worked.unpack(&|_| Some(1 << 40)).unwrap();
    assert!(matches!(first, Outcome::Unpacked { .. }), "{first:?}");
    let progress: Vec<_> = progress.try_iter().collect();
    for expected in [
        "finding a cloud build pack",
        "reading the cloud build pack manifest",
        "downloading and extracting the cloud build pack",
        "preparing the cloud build pack outputs",
        "installing the cloud build pack outputs",
    ] {
        assert!(progress.iter().any(|step| step == expected), "{progress:?}");
    }

    // An identical retry needs neither the mirror nor another disk-fit calculation, nor the
    // directories that a command of this verb still uses.
    let reader = command_lock(&worked.fixture.repo).unwrap();
    reader.lock_shared().unwrap();
    let part = worked.part();
    let bytes = fs::read(&part).unwrap();
    fs::write(&part, "").unwrap();
    let retry = worked
        .unpack(&|_| panic!("retry measured disk fit"))
        .unwrap();
    assert!(matches!(retry, Outcome::Skipped(reason) if reason.contains("already restored")));
    drop(reader);

    // The same commit can need a different set of outputs under a changed cloud policy.
    fs::write(&part, bytes).unwrap();
    let changed = worked
        .fixture
        .trees
        .unpack_cloud_pack_with(&worked.tree, &worked.url, &[], None, &|_| Some(1 << 40))
        .unwrap();
    let Outcome::Unpacked { dirs, .. } = changed else {
        panic!("{changed:?}");
    };
    fs::remove_dir_all(worked.fixture.repo.join(&dirs[0])).unwrap();
    let missing = worked
        .fixture
        .trees
        .unpack_cloud_pack_with(&worked.tree, &worked.url, &[], None, &|_| Some(1 << 40))
        .unwrap();
    assert!(matches!(missing, Outcome::Unpacked { .. }), "{missing:?}");
}

#[test]
fn a_pack_that_fits_once_caches_are_trimmed_is_unpacked() {
    let worked = worked();
    let cache = worked.cache.clone();
    let outcome = worked.unpack(&|_| {
        Some(if cache.exists() {
            4_000_000_000
        } else {
            1 << 40
        })
    });
    assert!(
        matches!(outcome, Ok(Outcome::Unpacked { .. })),
        "{outcome:?}"
    );
    assert!(!worked.library.exists());
}

#[test]
fn a_pack_that_never_fits_leaves_the_checkouts_build() {
    let worked = worked();
    let outcome = worked.unpack(&|_| Some(3_000_000_000)).unwrap();
    let Outcome::NoRoom(short) = outcome else {
        panic!("{outcome:?}");
    };
    assert!(short.reason.contains("3.0 GB free"), "{short}");
    assert!(!worked.cache.exists());
    worked.assert_keeps_its_build();
}

/// A refresh that cannot fit says so while a check of its own verb still reads the outputs.
#[test]
fn a_refresh_that_does_not_fit_leaves_the_directories_without_waiting() {
    let (fixture, url) = super::super::repack::tests::behind_its_mirror();
    let tree = TreeId::new(CHECKOUT_TREE).unwrap();
    let reader = command_lock(&fixture.repo).unwrap();
    reader.lock_shared().unwrap();
    let before = recorded(&fixture.repo);
    let paths = [REQUIRED.to_owned()];
    let next = super::super::NextBuild {
        paths: &paths,
        built: &|| None,
        passed: None,
        target: Some("out"),
    };
    let short = |_: &Path| Some(3_000_000_000);
    let outcome = fixture
        .trees
        .refresh_cloud_pack_with(&tree, &url, &next, &super::super::fetch, &short)
        .unwrap();
    assert!(matches!(outcome, Outcome::NoRoom(_)), "{outcome:?}");
    assert_eq!(recorded(&fixture.repo), before);
    drop(reader);
}

#[test]
fn a_disk_without_room_for_the_download_starts_none() {
    let worked = worked();
    fs::write(worked.part(), "").unwrap();
    let outcome = worked.unpack(&|_| Some(1)).unwrap();
    let Outcome::NoRoom(short) = outcome else {
        panic!("{outcome:?}");
    };
    assert!(short.reason.contains("downloading the pack"), "{short}");
    worked.assert_keeps_its_build();
}

#[test]
fn a_pack_cut_short_twice_leaves_the_checkouts_build_and_says_why() {
    let worked = worked();
    fs::write(worked.part(), "").unwrap();
    let error = worked.unpack(&|_| None).unwrap_err();
    assert!(error.contains("is 0 bytes, not"), "{error}");
    worked.assert_keeps_its_build();
}

#[test]
fn a_pack_cut_short_once_is_downloaded_again() {
    let worked = worked();
    let part = worked.part();
    let whole = fs::read(&part).unwrap();
    fs::write(&part, "").unwrap();
    // Free space is read as each attempt starts, so the second reading is after the first
    // download failed.
    let readings = Cell::new(0);
    let outcome = worked.unpack(&|_| {
        readings.set(readings.get() + 1);
        if readings.get() == 2 {
            fs::write(&part, &whole).unwrap();
        }
        None
    });
    assert!(
        matches!(outcome, Ok(Outcome::Unpacked { .. })),
        "{outcome:?}"
    );
}
