//! A build pack that needs 41.8 GB, on a container with 15 GB free.

use super::*;

const DIRS: [&str; 2] = ["target", "engine/target"];

/// Tenths of a gigabyte, which with the 4 GB margin add up to 41.8 GB.
const SIZES: [(&str, u64); 2] = [("target", 320), ("engine/target", 58)];

const PARTS: [(&str, u64); 3] = [
    ("target/release", 216),
    ("engine/target/release", 2),
    ("engine/target/clippy", 52),
];

/// A pack whose release binary is a hard link to the unit it was linked from, as Cargo leaves it
/// when two folders share a build directory. `parts` are the manifest's, in tenths of a gigabyte.
fn oversized(name: &str, parts: &[(&str, u64)]) -> Fixture {
    let f = Fixture::new(name, false, RUSTC);
    let donor = f.clone.with_file_name("donor");
    let unit = donor.join("target/release/build/app/0123/out/app");
    write(&unit, "release");
    write(&donor.join("target/debug/libkept.rlib"), "lib");
    write(&donor.join("engine/target/debug/app"), "debug");
    write(&donor.join("engine/target/clippy/debug/kept.rmeta"), "meta");
    let binary = donor.join("engine/target/release/app");
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    fs::hard_link(&unit, &binary).unwrap();
    let bytes = |sizes: &[(&str, u64)]| -> Vec<(String, u64)> {
        let whole = sizes
            .iter()
            .map(|(dir, n)| ((*dir).to_owned(), n * GB / 10));
        whole.collect()
    };
    let manifest = serde_json::json!({
        "version": 1,
        "commit": f.packed.as_str(),
        "root": donor.display().to_string(),
        "cargo_home": f.donor_cargo_home.display().to_string(),
        "rustc": RUSTC,
        "times": [["src/kept.rs", RECORDED]],
        "sizes": bytes(&SIZES),
        "parts": bytes(parts),
    });
    fs::write(donor.join(MANIFEST), manifest.to_string()).unwrap();
    let out = Command::new("sh")
        .env("COPYFILE_DISABLE", "1")
        .current_dir(&donor)
        .args([
            "-c",
            "tar --format ustar -c -f - cloud-pack.json target engine/target | zstd -3 -q -c",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let name = super::name(&f.packed);
    fs::write(f.mirror.join(format!("{name}.part-00")), &out.stdout).unwrap();
    fs::write(
        f.mirror.join(format!("{name}.parts")),
        format!("{name}.part-00 {}\n", out.stdout.len()),
    )
    .unwrap();
    f
}

fn unpack_with_15_gb(f: &Fixture) -> Outcome {
    unpack_with_free(f, &|_| Some(15 * GB))
}

fn unpack_with_free(f: &Fixture, free: &dyn Fn(&Path) -> Option<u64>) -> Outcome {
    unpack(&Pack {
        url: &format!("file://{}", f.mirror.display()),
        checkout: &f.clone,
        dirs: &DIRS.map(str::to_owned),
        rustc: RUSTC,
        cargo_home: &f.cargo_home,
        home: &f.home,
        built: None,
        required: &REQUIRED.map(str::to_owned),
        free,
        fallback: None,
    })
    .unwrap()
}

#[test]
fn an_oversized_pack_without_parts_reports_the_free_space_and_changes_nothing() {
    let f = oversized("oversized", &[]);
    let Outcome::NoRoom(short) = unpack_with_15_gb(&f) else {
        panic!("a pack that needs 41.8 GB was taken");
    };
    assert_eq!(short.free, 15 * GB);
    assert!(short.reason.contains("the pack needs 41.8 GB"), "{short}");
    assert!(!f.clone.join("target").exists());
    assert!(!staging(&f.clone).exists());
}

#[test]
fn an_oversized_pack_leaves_out_the_parts_that_few_checks_use() {
    let f = oversized("oversized-parts", &PARTS);
    let outcome = unpack_with_15_gb(&f);
    let Outcome::Unpacked {
        dirs, shortfall, ..
    } = outcome
    else {
        panic!("not unpacked: {outcome:?}");
    };
    assert_eq!(dirs, DIRS);
    assert_eq!(
        shortfall.expect("a shortfall").to_string(),
        "left out target/release (21.6 GB), engine/target/release (0.2 GB), \
         engine/target/clippy (5.2 GB) for lack of space: 15.0 GB free, 41.8 GB needed"
    );
    for kept in ["target/debug/libkept.rlib", "engine/target/debug/app"] {
        assert!(f.clone.join(kept).is_file(), "{kept}");
    }
    for left in [
        "target/release",
        "engine/target/release",
        "engine/target/clippy",
    ] {
        assert!(!f.clone.join(left).exists(), "{left}");
    }
}

#[test]
fn the_download_in_progress_does_not_cost_the_checkout_its_clippy_units() {
    let f = oversized("streamed-parts", &PARTS);
    // Without release, 16 GB of outputs fit alongside a 4 GB download on a disk
    // with 22 GB free. A reading during the download sees only 18 GB free.
    let before = std::cell::Cell::new(true);
    let outcome = unpack_with_free(&f, &|_| {
        Some(if before.replace(false) { 22 } else { 18 } * GB)
    });
    let Outcome::Unpacked {
        shortfall: Some(short),
        ..
    } = outcome
    else {
        panic!("not unpacked: {outcome:?}");
    };
    assert_eq!(
        fs::read(f.clone.join("engine/target/clippy/debug/kept.rmeta")).unwrap(),
        b"meta"
    );
    assert!(!f.clone.join("target/release").exists());
    assert_eq!(short.free, 22 * GB);
}
