//! A ticket whose checks use a folder the pack keeps outside the checkout, such as a count
//! gate's build, keeps that folder on a short disk.

use super::*;
use crate::trees::seed_pack::keep_outside;

/// What an unpack of [`make_pack_with_client`]'s pack did with `free` bytes, when the ticket's
/// checks use its `outside` folder: the target directories swapped in, whether the folder was
/// placed, and what the shortfall said.
fn unpack_wanting_gate(name: &str, free: u64) -> (Fixture, Vec<String>, bool, String) {
    let f = Fixture::new(name, false, RUSTC);
    let donor = f.clone.with_file_name("donor");
    let dir = f.clone.parent().unwrap().to_path_buf();
    make_pack_with_client(&donor, &dir, &f.mirror, &f.packed, RUSTC);
    keep_outside(&f.clone, &["targets/gate".to_owned()]);
    let url = format!("file://{}", f.mirror.display());
    let dirs = vec!["engine/target".to_owned(), "client/target".to_owned()];
    let required = vec!["engine/crates/**".to_owned(), "client/crates/**".to_owned()];
    let outcome = unpack(&Pack {
        url: &url,
        checkout: &f.clone,
        dirs: &dirs,
        rustc: RUSTC,
        cargo_home: &f.cargo_home,
        home: &f.home,
        built: None,
        required: &required,
        reserve: 0,
        free: &|_| Some(free),
        fallback: None,
    })
    .unwrap();
    let Outcome::Unpacked {
        dirs, shortfall, ..
    } = outcome
    else {
        panic!("not unpacked: {outcome:?}");
    };
    let placed = f.home.join("targets/gate").is_dir();
    let said = shortfall.map_or_else(String::new, |s| s.to_string());
    (f, dirs, placed, said)
}

#[test]
fn a_wanted_folder_is_kept_over_a_later_listed_workspace() {
    // Everything needs 38 GB. Without the ticket's need, 35 GB leaves out the 4 GB folder.
    let (_f, dirs, placed, said) = unpack_wanting_gate("count-kept", 35 * GB);
    assert!(placed);
    assert_eq!(dirs, ["engine/target"]);
    assert_eq!(
        said,
        "left out client/target (20.0 GB) for lack of space: 35.0 GB free, 38.0 GB needed"
    );
}

#[test]
fn a_disk_with_room_for_everything_keeps_everything() {
    let (_f, dirs, placed, said) = unpack_wanting_gate("count-all", 38 * GB);
    assert!(placed);
    assert_eq!(dirs, ["engine/target", "client/target"]);
    assert_eq!(said, "");
}

#[test]
fn a_wanted_folder_that_cannot_fit_is_reported_and_the_first_workspace_is_kept() {
    let (f, dirs, placed, said) = unpack_wanting_gate("count-short", 15 * GB);
    assert!(!placed);
    assert_eq!(dirs, ["engine/target"]);
    assert!(
        said.ends_with("; the ticket's checks use gate, which did not fit"),
        "{said}"
    );
    // The next ticket's record replaces this one.
    keep_outside(&f.clone, &[]);
    assert!(wanted_outside(&f.clone).is_empty());
}
