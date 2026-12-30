//! A build pack that needs 41.8 GB, on a container with 15 GB free.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;

use super::*;

const DIRS: [&str; 2] = ["target", "engine/target"];

/// Tenths of a gigabyte, which with the 4 GB margin add up to 41.8 GB.
const SIZES: [(&str, u64); 2] = [("target", 320), ("engine/target", 58)];

const PARTS: [(&str, u64); 3] = [
    ("target/release", 216),
    ("engine/target/release", 2),
    ("engine/target/clippy", 52),
];

/// A megabyte that does not compress.
fn noise() -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let words = (0..1 << 17).flat_map(|_| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state.to_le_bytes()
    });
    words.collect()
}

/// A pack whose release binary is a hard link to the unit it was linked from, as Cargo leaves it
/// when two folders share a build directory. `parts` are the manifest's, in tenths of a gigabyte.
fn oversized(name: &str, parts: &[(&str, u64)], with_client: bool) -> Fixture {
    let f = Fixture::new(name, false, RUSTC);
    let donor = f.clone.with_file_name("donor");
    let unit = donor.join("target/release/build/app/0123/out/app");
    write(&unit, "release");
    write(&donor.join("target/debug/libkept.rlib"), "lib");
    // Without this the whole pack is one compressed block, and no part of it arrives after the
    // manifest does.
    fs::write(donor.join("target/debug/noise"), noise()).unwrap();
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
    unpack_from(f, &format!("file://{}", f.mirror.display()), free).unwrap()
}

fn unpack_from(
    f: &Fixture,
    url: &str,
    free: &dyn Fn(&Path) -> Option<u64>,
) -> Result<Outcome, String> {
    unpack(&Pack {
        url,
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

/// How the mirror answers one request for a part, in place of sending the whole of it.
#[derive(Clone, Copy)]
enum Reply {
    /// Sends this many bytes and closes, without having said how long the part is. `curl` calls
    /// that a success.
    Short(usize),
    /// Sends this many bytes after promising the whole part, which `curl` calls a failure.
    Broken(usize),
    /// Sends half of the part and then nothing until the client closes the connection.
    Stall,
}

/// An HTTP server of a fixture's mirror that answers the first requests for some parts badly.
struct Mirror {
    url: String,
    /// Every part requested, by its number, in order.
    requests: Arc<Mutex<Vec<String>>>,
    /// The most parts that were in the staging directory when a request arrived.
    on_disk: Arc<Mutex<usize>>,
    /// Hears of each stalled reply when it stalls, and again when its client is gone.
    stalled: Receiver<()>,
}

/// What each connection's thread needs.
#[derive(Clone)]
struct Served {
    dir: PathBuf,
    staging: PathBuf,
    replies: Arc<Mutex<HashMap<String, VecDeque<Reply>>>>,
    requests: Arc<Mutex<Vec<String>>>,
    on_disk: Arc<Mutex<usize>>,
    stalled: Sender<()>,
}

impl Mirror {
    fn serve(f: &Fixture, replies: &[(&str, &[Reply])]) -> Mirror {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (sender, stalled) = channel();
        let replies = replies
            .iter()
            .map(|(part, replies)| ((*part).to_owned(), replies.iter().copied().collect()));
        let served = Served {
            dir: f.mirror.clone(),
            staging: staging(&f.clone),
            replies: Arc::new(Mutex::new(replies.collect())),
            requests: Arc::default(),
            on_disk: Arc::default(),
            stalled: sender,
        };
        let (requests, on_disk) = (Arc::clone(&served.requests), Arc::clone(&served.on_disk));
        thread::spawn(move || {
            for client in listener.incoming() {
                let (served, client) = (served.clone(), client.unwrap());
                thread::spawn(move || served.answer(client));
            }
        });
        Mirror {
            url,
            requests,
            on_disk,
            stalled,
        }
    }

    /// How many times each part was requested, for the parts requested more than once.
    fn repeated(&self) -> Vec<(String, usize)> {
        let requests = self.requests.lock().unwrap();
        let parts: HashSet<&String> = requests.iter().collect();
        let mut repeated: Vec<_> = parts
            .into_iter()
            .map(|part| (part.clone(), requests.iter().filter(|r| *r == part).count()))
            .filter(|(_, times)| *times > 1)
            .collect();
        repeated.sort();
        repeated
    }
}

impl Served {
    fn answer(&self, mut client: TcpStream) {
        let mut request = Vec::new();
        let mut byte = [0];
        while !request.ends_with(b"\r\n\r\n") && client.read(&mut byte).is_ok_and(|n| n == 1) {
            request.push(byte[0]);
        }
        let request = String::from_utf8(request).unwrap();
        let Some(path) = request.split(' ').nth(1) else {
            return;
        };
        let Ok(body) = fs::read(self.dir.join(path.trim_start_matches('/'))) else {
            let _ = client.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            return;
        };
        let mut reply = None;
        if let Some((_, part)) = path.split_once(".part-") {
            let held = fs::read_dir(&self.staging).map_or(0, |entries| {
                let names = entries.flatten().map(|entry| entry.file_name());
                names
                    .filter(|name| name.to_string_lossy().contains(".part-"))
                    .count()
            });
            let mut on_disk = self.on_disk.lock().unwrap();
            *on_disk = held.max(*on_disk);
            self.requests.lock().unwrap().push(part.to_owned());
            let mut replies = self.replies.lock().unwrap();
            reply = replies.get_mut(part).and_then(VecDeque::pop_front);
        }
        let (length, sent) = match reply {
            None => (Some(body.len()), body.len()),
            Some(Reply::Short(sent)) => (None, sent),
            Some(Reply::Broken(sent)) => (Some(body.len()), sent),
            Some(Reply::Stall) => (Some(body.len()), body.len() / 2),
        };
        let length = length.map_or(String::new(), |n| format!("Content-Length: {n}\r\n"));
        let head = format!("HTTP/1.1 200 OK\r\nConnection: close\r\n{length}\r\n");
        // A client that was killed closes its end at any point, which is no fault here.
        let _ = client
            .write_all(head.as_bytes())
            .and_then(|()| client.write_all(&body[..sent]));
        if matches!(reply, Some(Reply::Stall)) {
            let _ = self.stalled.send(());
            let _ = client.read(&mut byte);
            let _ = self.stalled.send(());
        }
    }
}

#[test]
fn only_the_parts_that_arrive_short_are_downloaded_again() {
    let f = oversized("short-parts", &PARTS, false);
    let mirror = Mirror::serve(
        &f,
        &[
            ("00", &[Reply::Short(100)]),
            ("03", &[Reply::Broken(2000), Reply::Short(0)]),
            ("17", &[Reply::Short(3000)]),
        ],
    );
    let outcome = unpack_from(&f, &mirror.url, &|_| None).unwrap();
    let Outcome::Unpacked { bytes, .. } = outcome else {
        panic!("{outcome:?}");
    };
    // Each part counts once, and its failed attempts not at all.
    let parts = fs::read_dir(&f.mirror).unwrap().flatten();
    let whole: u64 = parts
        .filter(|entry| entry.file_name().to_string_lossy().contains(".part-"))
        .map(|entry| entry.metadata().unwrap().len())
        .sum();
    assert_eq!(bytes, whole);
    for (path, content) in [
        ("target/debug/noise", noise()),
        ("target/debug/libkept.rlib", b"lib".to_vec()),
        ("target/release/build/app/0123/out/app", b"release".to_vec()),
        ("engine/target/debug/app", b"debug".to_vec()),
        ("engine/target/clippy/debug/kept.rmeta", b"meta".to_vec()),
        ("engine/target/release/app", b"release".to_vec()),
    ] {
        assert!(fs::read(f.clone.join(path)).unwrap() == content, "{path}");
    }
    let again = [("00", 2), ("03", 3), ("17", 2)].map(|(part, n)| (part.to_owned(), n));
    assert_eq!(mirror.repeated(), again);
    let on_disk = *mirror.on_disk.lock().unwrap();
    assert!(on_disk <= 8, "{on_disk} parts were on disk at once");
    assert!(!staging(&f.clone).exists());
}

/// Part 0 holds the manifest, and part 12 arrives while the files are extracted.
#[test]
fn a_part_that_always_arrives_short_ends_the_download_without_repeating_the_others() {
    for part in ["00", "12"] {
        let f = oversized(&format!("always-short-{part}"), &PARTS, false);
        let short = [Reply::Short(1234), Reply::Short(1865), Reply::Short(0)];
        let mirror = Mirror::serve(&f, &[(part, &short.repeat(4))]);
        let error = unpack_from(&f, &mirror.url, &|_| None).unwrap_err();
        assert!(
            error.contains(&format!("part-{part} is 0 bytes, not ")),
            "{error}"
        );
        assert!(error.contains("on the last of 3 attempts"), "{error}");
        assert_eq!(mirror.repeated(), [(part.to_owned(), 3)]);
        assert!(!staging(&f.clone).exists());
        assert!(!f.clone.join("target").exists());
    }
}

/// The stop arrives while a retried part is half downloaded and the parts after it are in the
/// window.
#[test]
fn a_cancelled_unpack_ends_its_downloads() {
    for part in ["00", "12"] {
        let f = oversized(&format!("cancelled-{part}"), &PARTS, false);
        let mirror = Mirror::serve(&f, &[(part, &[Reply::Short(10), Reply::Stall])]);
        let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
        let work = steps.begin(
            crate::steps::Kind::Verb("start".to_owned()),
            crate::steps::Work::default(),
        );
        let error = thread::scope(|scope| {
            let unpacking = scope.spawn(|| {
                let _entered = work.enter();
                unpack_from(&f, &mirror.url, &|_| None).unwrap_err()
            });
            mirror.stalled.recv().unwrap();
            work.request_stop().unwrap();
            unpacking.join().unwrap()
        });
        assert!(error.contains("the unpack was stopped"), "{error}");
        // The stalled reply ends only when the `curl` that asked for it is gone.
        mirror.stalled.recv().unwrap();
        assert_eq!(mirror.repeated(), [(part.to_owned(), 2)]);
        assert!(!staging(&f.clone).exists());
        assert!(!f.clone.join("target").exists());
    }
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
