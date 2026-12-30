//! Edited files stay newer than what a pack brings, whatever the packing machine's clock said and
//! whenever a folder arrives.

use super::*;
use crate::trees::seed::set_modified;

/// A container unpacks a family's folder long after it touched the checkout's edited files. When
/// the packing machine's clock was ahead, the folder's outputs carry later times than those
/// files, and Cargo would run the count gate on the code before the edit.
#[test]
fn a_deferred_folder_is_older_than_the_edited_files() {
    let f = Fixture::new("outside-ahead", false, RUSTC);
    let donor = f.clone.with_file_name("donor");
    let dir = f.clone.parent().unwrap();
    let ahead = donor.join("gate/release/.fingerprint/kept-4567/invoked.timestamp");
    write(&ahead, "");
    set_modified(&ahead, SystemTime::now() + Duration::from_secs(3600)).unwrap();
    make_pack_with_families(&donor, dir, &f.mirror, &f.packed, RUSTC, &["counts"]);
    write(&f.clone.join("src/edited.rs"), "uncommitted");
    f.unpack(None).unwrap();
    let differing = ["src/changed.rs", "src/edited.rs"];
    for path in differing {
        let earlier = SystemTime::now() - Duration::from_secs(60);
        set_modified(&f.clone.join(path), earlier).unwrap();
    }
    let url = format!("file://{}", f.mirror.display());
    let pack = Pack {
        url: &url,
        checkout: &f.clone,
        dirs: &DIRS.map(str::to_owned),
        rustc: RUSTC,
        cargo_home: &f.cargo_home,
        home: &f.home,
        built: None,
        required: &[],
        reserve: 0,
        free: &|_| Some(10 * GB),
        fallback: None,
    };
    super::outside::unpack_outside(&pack, &f.packed, "counts", &fetch).unwrap();
    let output = f
        .home
        .join("targets/gate/release/.fingerprint/kept-4567/invoked.timestamp");
    for path in differing {
        assert!(modified(&f.clone.join(path)) > modified(&output), "{path}");
    }
    assert_eq!(modified(&f.clone.join("src/kept.rs")), recorded());
}

/// A disk too short for a target directory leaves the checkout's own one in place. It was built
/// from other content of the files that now take the pack's earlier times.
#[test]
fn a_target_directory_left_in_place_is_older_than_the_files_that_take_new_times() {
    let f = Fixture::new("kept-target", true, RUSTC);
    let own = f.clone.join("ignite/target/debug/own.txt");
    write(&own, "own");
    let outcome = f.unpack_with_free(None, &|_| Some(15 * GB)).unwrap();
    assert!(
        matches!(&outcome, Outcome::Unpacked { dirs, .. } if dirs == &["engine/target"]),
        "{outcome:?}"
    );
    assert!(modified(&own) < modified(&f.clone.join("src/kept.rs")));
}

/// A rebase or an edit can write a file while the unpack reads what git says. The file keeps no
/// time of the pack's, or the edit would never be compiled.
#[test]
fn a_file_written_during_the_unpack_does_not_take_the_recorded_time() {
    let f = Fixture::new("written-during", true, RUSTC);
    let manifest = Manifest {
        version: VERSION,
        commit: f.packed.to_string(),
        root: String::new(),
        cargo_home: String::new(),
        rustc: RUSTC.to_owned(),
        times: vec![("src/kept.rs".to_owned(), RECORDED)],
        outside: Vec::new(),
        sizes: Vec::new(),
        parts: Vec::new(),
        products: None,
    };
    let file = f.clone.join("src/kept.rs");
    let earlier = SystemTime::now() - Duration::from_secs(60);
    set_modified(&file, earlier).unwrap();
    let ceiling = times::ceiling();
    let entries = times::times(&f.clone, &f.packed, &manifest, ceiling).unwrap();
    write(&file, "edited meanwhile");
    times::apply(&f.clone, &entries, &[]).unwrap();
    assert!(modified(&file) > ceiling);
}
