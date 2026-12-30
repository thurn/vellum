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
fn oversized(name: &str, parts: &[(&str, u64)], with_client: bool) -> Fixture {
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
    let mut sizes = SIZES.to_vec();
    let mut dirs = DIRS.to_vec();
    if with_client {
        write(&donor.join("client/target/debug/app"), "client");
        let size = parts
            .iter()
            .find(|(dir, _)| *dir == "client/target/boundary")
            .map_or(60, |(_, bytes)| {
                write(&donor.join("client/target/boundary/check"), "boundary");
                bytes + 2
            });
        sizes.push(("client/target", size));
        dirs.push("client/target");
    }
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
        "sizes": bytes(&sizes),
        "parts": bytes(parts),
    });
    fs::write(donor.join(MANIFEST), manifest.to_string()).unwrap();
    let out = Command::new("sh")
        .env("COPYFILE_DISABLE", "1")
        .current_dir(&donor)
        .arg("-c")
        .arg(format!(
            "tar --format ustar -c -f - cloud-pack.json {} | zstd -3 -q -c",
            dirs.join(" ")
        ))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let name = super::name(&f.packed);
    let mut index = String::new();
    for (number, bytes) in out.stdout.chunks(out.stdout.len().div_ceil(24)).enumerate() {
        let part = format!("{name}.part-{number:02}");
        fs::write(f.mirror.join(&part), bytes).unwrap();
        writeln!(index, "{part} {}", bytes.len()).unwrap();
    }
    fs::write(f.mirror.join(format!("{name}.parts")), index).unwrap();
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
        reserve: 0,
        free,
        fallback: None,
    })
    .unwrap()
}

#[test]
fn an_oversized_pack_without_parts_reports_the_free_space_and_changes_nothing() {
    let f = oversized("oversized", &[], false);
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
    let f = oversized("oversized-parts", &PARTS, false);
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
    let f = oversized("streamed-parts", &PARTS, false);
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

#[test]
fn the_download_window_leaves_room_for_clippy_on_a_short_disk() {
    let f = oversized("windowed-parts", &PARTS, true);
    let url = format!("file://{}", f.mirror.display());
    let found = lookup::find(&url, &f.clone, &f.packed, None, &fetch)
        .unwrap()
        .unwrap();
    let stage = staging(&f.clone);
    clear(&stage).unwrap();
    let mut stream = Stream::start(&url, &found.parts, &stage).unwrap();
    let manifest = read_manifest(&stream.first_member(MANIFEST).unwrap(), &found, RUSTC)
        .unwrap()
        .unwrap();

    // The mirror can send over 6 GB in total. The 16 GB of debug and Clippy outputs fit on
    // a disk with 21 GB free when at most eight parts are on disk at once. The saved disk
    // space goes to the Clippy outputs in the first workspace before the client's binaries.
    let parts: Vec<_> = (0..24)
        .map(|n| (format!("part-{n:02}"), 256 * 1024 * 1024))
        .collect();
    let space = fit::download_space(&parts, Some(21 * GB), 0).unwrap();
    let plan = outside::plan_fit(
        &manifest,
        &["target", "engine/target", "client/target"].map(str::to_owned),
        &["engine/crates/**", "client/crates/**"].map(str::to_owned),
        &[],
        space,
    )
    .unwrap();
    assert_eq!(
        plan.left_out,
        ["target/release", "engine/target/release", "client/target"]
    );
    let new = stage.join("new");
    fs::create_dir(&new).unwrap();
    stream.extract_rest(&new, &plan.left_out).unwrap();
    assert_eq!(
        fs::read(new.join("engine/target/clippy/debug/kept.rmeta")).unwrap(),
        b"meta"
    );
    assert!(!new.join("client/target").exists());
    assert_eq!(fs::read_dir(&stage).unwrap().count(), 1);
}

#[test]
fn startup_leaves_room_for_debug_and_a_later_gate_can_restore_clippy() {
    let mut parts = PARTS.to_vec();
    parts.push(("client/target/boundary", 72));
    let f = oversized("startup-reserve", &parts, true);
    let url = format!("file://{}", f.mirror.display());
    let dirs = ["target", "engine/target", "client/target"].map(str::to_owned);
    let required = ["client/**", "engine/crates/**", "client/crates/**"].map(str::to_owned);
    let mut pack = Pack {
        url: &url,
        checkout: &f.clone,
        dirs: &dirs,
        rustc: RUSTC,
        cargo_home: &f.cargo_home,
        home: &f.home,
        built: None,
        required: &required,
        reserve: 0,
        free: &|_| Some(31 * GB),
        fallback: None,
    };
    // The default restore takes 11 GB of debug files, 5.2 GB of Clippy and
    // 7.2 GB of boundary checks. Only 7.6 GB remains for the first command.
    let probe = |pack: &Pack| {
        let PackProbe::Fits {
            shortfall: Some(short),
            ..
        } = outside::probe(pack).unwrap()
        else {
            panic!("expected a partial restore");
        };
        short
    };
    let remaining = |short: &Shortfall, margin| {
        short.free + margin + short.left_out.iter().map(|(_, bytes)| bytes).sum::<u64>()
            - short.needed
    };
    assert_eq!(remaining(&probe(&pack), fit::MARGIN), 7_600_000_000);
    pack.reserve = 20 * GB;
    let planned = probe(&pack);
    let Outcome::Unpacked {
        shortfall: Some(short),
        ..
    } = unpack(&pack).unwrap()
    else {
        panic!("expected a partial restore");
    };
    assert_eq!(short, planned);
    assert_eq!(remaining(&short, pack.reserve), 20 * GB);
    for path in [
        "target/debug/libkept.rlib",
        "client/target/debug/app",
        "engine/target/debug/app",
    ] {
        assert!(f.clone.join(path).is_file(), "{path}");
    }
    let clippy = "engine/target/clippy";
    assert!(!f.clone.join(clippy).exists());
    assert!(!f.clone.join("client/target/boundary").exists());

    // A refresh before a gate build uses the ordinary reserve and checks
    // that the requested product is present before replacing the tree.
    let found = lookup::find(&url, &f.clone, &f.packed, None, &fetch)
        .unwrap()
        .unwrap();
    pack.reserve = 0;
    pack.required = &required[1..];
    pack.free = &|_| Some(20 * GB);
    let stage = staging(&f.clone);
    clear(&stage).unwrap();
    // Staging 11 GB of debug files and 5.2 GB of Clippy with the normal
    // 4 GB margin needs 20.2 GB. Below that, leave the checkout for Cargo.
    let result = unpack_in(&pack, &found, Some(clippy), &stage, || Ok(())).unwrap();
    assert!(matches!(result, Outcome::NotUseful(_)), "{result:?}");
    assert!(f.clone.join("client/target/debug/app").is_file());
    assert!(!f.clone.join(clippy).exists());

    pack.free = &|_| Some(20_200_000_000);
    clear(&stage).unwrap();
    let result = unpack_in(&pack, &found, Some(clippy), &stage, || Ok(())).unwrap();
    assert!(matches!(result, Outcome::Unpacked { .. }), "{result:?}");
    assert!(f.clone.join(clippy).join("debug/kept.rmeta").is_file());
}

/// Three things make a client build slow on a short disk, and only the first two compile:
/// the restore never brought an output, cleanup deleted it later, or another build holds it
/// and this one waits.
#[cfg(unix)]
#[test]
fn a_slow_build_is_an_omitted_output_a_discarded_one_or_a_live_writer() {
    use super::super::products::{Product, rebuild_reason, remember, restored};
    let f = crate::trees::tests::Fixture::checkout_only(1);
    let tree = f.lease("T.1", false).tree;
    let repo = f.repo.clone();
    write(
        &repo.join("ignite.toml"),
        r#"[repository]
remote = "origin"
staging = "staging"
master = "master"
trees = ".trees"
checks = "checks"
[hub]
url = "http://127.0.0.1:1"
project = "demo"
[gate]
threshold = 0.004
seconds = 60
"#,
    );
    write(
        &repo.join("checks/products.toml"),
        r#"[product.headless]
build = "cargo build"
inputs = ["src/**"]
outputs = ["target", "client/target"]
[product.boundary]
build = "cargo check"
inputs = ["src/**"]
outputs = ["boundary/target"]
"#,
    );
    let outputs = ["client/target", "boundary/target"].map(str::to_owned);
    f.trees.config().compiled_outputs.set(outputs.into());
    write(&repo.join("client/target/app"), "client");

    // The restore had room for everything but the boundary target.
    let built: Vec<Product> = serde_json::from_value(serde_json::json!([
        { "name": "headless", "state": "built" },
        { "name": "boundary", "state": "built" },
    ]))
    .unwrap();
    let short = Shortfall {
        left_out: vec![("boundary/target".to_owned(), GB)],
        free: GB,
        needed: 2 * GB,
        unkept: Vec::new(),
    };
    let products = restored(&repo, Some(built), Some(&short));
    let packed = Commit::new("a".repeat(40)).unwrap();
    remember(&repo, &packed, products.as_deref());
    write(&super::super::record_file(&repo), &format!("{packed}\n"));

    let unit = ignite_core::protocol::hub::CompileUnit {
        crate_name: "app".into(),
        mode: "build".into(),
        instructions: None,
        cpu_s: 1.0,
        rebuilt: true,
        hash_changed: Some(false),
    };
    let reason = |product: &str, units: &[_]| {
        let declared = serde_json::from_value(serde_json::json!({
            "build": "cargo build",
            "inputs": ["src/**"],
            "outputs": ["target"],
        }))
        .unwrap();
        let graph = ignite_core::inputs::CrateGraph::default();
        rebuild_reason(&repo, product, &declared, &[], &graph, units)
    };
    let compiled = std::slice::from_ref(&unit);
    assert_eq!(
        reason("boundary", compiled).unwrap(),
        format!(
            "pack {packed} has boundary omitted (left out boundary/target for lack of disk space)"
        )
    );

    // A live writer keeps its output. A build that waits for it compiles nothing.
    let writing = ["client/target".to_owned()];
    let writer = crate::build::try_outputs(&repo, Some(&writing), &crate::build::Use::Replace)
        .unwrap()
        .unwrap();
    assert_eq!(f.trees.discard_output(&tree, "client/target").unwrap(), 0);
    assert!(repo.join("client/target/app").is_file());
    assert_eq!(reason("headless", &[]), None);
    assert_eq!(reason("headless", compiled), None);
    drop(writer);

    // Cleanup deletes the output that the restore brought.
    assert!(f.trees.discard_output(&tree, "client/target").unwrap() > 0);
    assert_eq!(
        reason("headless", compiled).unwrap(),
        format!("pack {packed} has headless partial (discarded client/target to free disk space)")
    );
}
