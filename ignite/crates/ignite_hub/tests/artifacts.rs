//! Build artifacts against real hub listeners: an upload on the private listener downloads
//! byte for byte from the public one, which refuses uploads; what an upload refuses; and
//! upkeep, which keeps the newest artifacts of each kind.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use ignite_core::config::{Config, MirrorConfig};
use ignite_core::time::Timestamp;
use ignite_hub::artifacts::{ArtifactFiles, Refused};
use ignite_hub::server::HubServer;
use ignite_hub::upkeep::Upkeep;
use ignite_store::hub;

const CONFIG: &str = r#"
[repository]
remote = "origin"
staging = "staging"
master = "master"
trees = "trees"
checks = "checks"

[hub]
url = "http://127.0.0.1:0"
project = "pj"

[gate]
threshold = 0.004
cap = 400

[machine.m1]
os = "macos"
ticket_trees = 1
landing_trees = 1
trees_disk_gb = 10
floor = { batch = 1, tip = 1 }
"#;

/// The status and body of one request.
fn send(
    address: SocketAddr,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: &[u8],
) -> (u16, Vec<u8>) {
    let (status, _, body) = send_request(address, method, path, token, "", body);
    (status, body)
}

fn send_request(
    address: SocketAddr,
    method: &str,
    path: &str,
    token: Option<&str>,
    headers: &str,
    body: &[u8],
) -> (u16, String, Vec<u8>) {
    let auth = token.map_or_else(String::new, |token| {
        format!("Authorization: Bearer {token}\r\nX-Actor: tester\r\n")
    });
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: hub\r\nConnection: close\r\n{auth}{headers}\
         Content-Length: {}\r\n\r\n",
        body.len()
    );
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(head.as_bytes()).unwrap();
    // The hub may answer a refused body before reading it all.
    let _ = stream.write_all(body);
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).unwrap();
    let split = reply.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let head = String::from_utf8_lossy(&reply[..split]).into_owned();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    (
        status,
        head.to_ascii_lowercase(),
        reply[split + 4..].to_vec(),
    )
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-artifacts-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn an_upload_on_the_private_listener_downloads_from_the_public_one() {
    let dir = temp("routes");
    let conn = hub::open(&dir.join("hub.sqlite")).unwrap();
    let token = hub::tokens::issue(&conn, &"m-1".parse().unwrap()).unwrap();
    let server = HubServer {
        config: Config::parse("ignite.toml", CONFIG).unwrap(),
        listen: "127.0.0.1:0".to_owned(),
        database: dir.join("hub.sqlite"),
        wordmark: None,
    };
    let private = server.start().unwrap();
    let public = server.start_read_only().unwrap();
    let (private_at, public_at) = (private.address(), public.address());
    // Larger than one read buffer, with no repeating pattern a short copy could hide.
    let bytes: Vec<u8> = (0..3_000_000u32)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    let path = "/pj/api/artifacts/oracles-3f9a2c.tar.zst";

    // Uploads need a token and a valid name, and only the private listener takes them.
    assert_eq!(send(private_at, "PUT", path, None, &bytes).0, 401);
    assert_eq!(send(public_at, "PUT", path, Some(&token), &bytes).0, 405);
    let bad = "/pj/api/artifacts/oracles.tar.zst";
    assert_eq!(send(private_at, "PUT", bad, Some(&token), &bytes).0, 400);
    assert_eq!(send(public_at, "GET", path, None, b"").0, 404);

    let (status, reply) = send(private_at, "PUT", path, Some(&token), &bytes);
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&reply));
    let (status, downloaded) = send(public_at, "GET", path, None, b"");
    assert_eq!(status, 200);
    assert!(downloaded == bytes, "the download differs from the upload");
    let (status, headers, head) = send_request(public_at, "HEAD", path, None, "", b"");
    assert_eq!((status, head.len()), (200, 0));
    assert!(headers.contains("content-length: 3000000"));
    assert!(headers.contains("accept-ranges: bytes"));

    // The list is private.
    let (status, list) = send(private_at, "GET", "/pj/api/artifacts", None, b"");
    let list: serde_json::Value = serde_json::from_slice(&list).unwrap();
    assert_eq!(status, 200);
    assert_eq!(list["artifacts"][0]["name"], "oracles-3f9a2c.tar.zst");
    assert_eq!(list["artifacts"][0]["bytes"], 3_000_000);
    assert!(list["available_bytes"].is_u64());
    assert_eq!(
        send(public_at, "GET", "/pj/api/artifacts", None, b"").0,
        404
    );

    private.stop();
    public.stop();
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn the_public_listener_can_resume_an_interrupted_download() {
    let dir = temp("ranges");
    let database = dir.join("hub.sqlite");
    let files = ArtifactFiles::beside(&database, 64);
    let name = "oracles-123abc.tar.zst";
    let contents = b"abcdefghij";
    files.write(name, &mut &contents[..], None).unwrap();
    let public = HubServer {
        config: Config::parse("ignite.toml", CONFIG).unwrap(),
        listen: "127.0.0.1:0".to_owned(),
        database,
        wordmark: None,
    }
    .start_read_only()
    .unwrap();
    let path = format!("/pj/api/artifacts/{name}");
    let fetch = |headers: &str| send_request(public.address(), "GET", &path, None, headers, b"");

    for (request, start, end) in [
        ("bytes=4-", 4, 10),
        ("bytes=3-6", 3, 7),
        ("bytes=-2", 8, 10),
        ("bytes=8-120", 8, 10),
    ] {
        let (status, headers, body) = fetch(&format!("Range: {request}\r\n"));
        assert_eq!(status, 206);
        assert!(headers.contains(&format!("content-range: bytes {start}-{}/10", end - 1)));
        assert!(headers.contains(&format!("content-length: {}", end - start)));
        assert_eq!(body, contents[start..end]);
    }
    let (status, headers, body) = fetch("Range: bytes=10-\r\n");
    assert_eq!(status, 416);
    assert!(headers.contains("content-range: bytes */10"));
    assert!(body.is_empty());

    for request in [
        "Range: bytes=4-3\r\n",
        "Range: bytes=1-2,4-8\r\n",
        "Range: bytes=3-\r\nIf-Range: \"different\"\r\n",
    ] {
        let (status, headers, body) = fetch(request);
        assert_eq!(status, 200);
        assert!(!headers.contains("content-range:"));
        assert_eq!(body, contents);
    }
    public.stop();
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn an_upload_past_the_budget_is_refused_and_leaves_nothing() {
    let dir = temp("budget");
    let files = ArtifactFiles::new(dir.clone(), 10);
    files
        .write("a-1.tar.gz", &mut &b"123456"[..], Some(6))
        .unwrap();
    // A declared length past the budget is refused before reading, and an undeclared one as
    // the bytes pass it.
    let declared = files.write("b-1.tar.gz", &mut &b"12345"[..], Some(5));
    assert!(matches!(declared, Err(Refused::Full(_))), "{declared:?}");
    let streamed = files.write("b-1.tar.gz", &mut &b"12345"[..], None);
    assert!(matches!(streamed, Err(Refused::Full(_))), "{streamed:?}");
    let short = files.write("a-2.tar.gz", &mut &b"12"[..], Some(4));
    assert!(matches!(short, Err(Refused::Short { .. })), "{short:?}");
    // Replacing an artifact counts only the new bytes.
    files
        .write("a-1.tar.gz", &mut &b"1234567890"[..], None)
        .unwrap();
    assert_eq!(dir_names(&dir), ["a-1.tar.gz"]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn upkeep_keeps_the_newest_three_of_each_kind() {
    let dir = temp("upkeep");
    let files = ArtifactFiles::new(dir.clone(), 1_000);
    let start = SystemTime::UNIX_EPOCH + Duration::from_hours(500_000);
    let put = |name: &str, minutes: u64| {
        files.write(name, &mut &b"x"[..], Some(1)).unwrap();
        set_mtime(&dir.join(name), start + Duration::from_mins(minutes));
    };
    for (minutes, key) in [(1, "a"), (5, "e"), (2, "b"), (4, "d"), (3, "c")] {
        put(&format!("oracles-{key}.tar.zst"), minutes);
    }
    put("forge-z.tar.gz", 0);
    // An upload abandoned more than an hour ago, and one still in flight.
    for (name, minutes) in [(".upload-1-0", 0), (".upload-1-1", 100)] {
        let file = fs::File::create(dir.join(name)).unwrap();
        file.set_modified(start + Duration::from_mins(minutes))
            .unwrap();
    }
    let now = Timestamp::from_millis(1_800_000_000_000 + 101 * 60_000);
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap().with_artifacts(files.clone());
    let mut deleted = upkeep.pass(&mut conn, now).unwrap().artifacts_deleted;
    deleted.sort();
    assert_eq!(
        deleted,
        [".upload-1-0", "oracles-a.tar.zst", "oracles-b.tar.zst"]
    );
    assert_eq!(
        artifact_names(&files),
        [
            "forge-z.tar.gz",
            "oracles-c.tar.zst",
            "oracles-d.tar.zst",
            "oracles-e.tar.zst"
        ]
    );
    // Over a lowered budget, the oldest go, but never the newest of a kind.
    let tight = ArtifactFiles::new(dir.clone(), 2);
    let mut deleted = tight.tidy(now).unwrap();
    deleted.sort();
    assert_eq!(deleted, ["oracles-c.tar.zst", "oracles-d.tar.zst"]);
    // A lowered `[hub] artifact_keep` also prunes on the next upkeep pass.
    let kept_one = ArtifactFiles::new(dir.clone(), 1_000)
        .with_keep(BTreeMap::from([("oracles".to_owned(), 0)]));
    assert_eq!(kept_one.tidy(now).unwrap(), ["oracles-e.tar.zst"]);
    let _ = fs::remove_dir_all(dir);
}

/// A mirror command that appends its arguments, one line per run, to `calls` and exits with
/// the status in the file `status` (0 when that file does not exist).
fn mirror_script(dir: &std::path::Path) -> MirrorConfig {
    use std::os::unix::fs::PermissionsExt;
    let script = dir.join("mirror.sh");
    fs::write(
        &script,
        "#!/bin/sh\necho \"$1 $2\" >> \"$(dirname \"$0\")/calls\"\n\
         [ -f \"$(dirname \"$0\")/status\" ] && exit \"$(cat \"$(dirname \"$0\")/status\")\"\nexit 0\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    MirrorConfig {
        url: "https://mirror.example".to_owned(),
        command: vec![
            script.to_string_lossy().into_owned(),
            "{file}".to_owned(),
            "{name}".to_owned(),
        ],
        refresh_hours: std::collections::BTreeMap::new(),
    }
}

fn calls(dir: &std::path::Path) -> Vec<String> {
    fs::read_to_string(dir.join("calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn an_upload_is_mirrored_once_and_marked() {
    let dir = temp("mirror");
    let store = dir.join("artifacts");
    let files = ArtifactFiles::new(store.clone(), 1_000).with_mirror(&mirror_script(&dir), &dir);
    let name = "oracles-abc.tar.zst";
    files.write(name, &mut &b"x"[..], Some(1)).unwrap();
    files.wait_for_mirror();
    let expected = format!("{} {name}", store.join(name).display());
    assert_eq!(calls(&dir), std::slice::from_ref(&expected));
    assert!(store.join(".mirrored-oracles-abc.tar.zst").exists());
    // Upkeep finds the marker and runs nothing.
    files.mirror_pending();
    files.wait_for_mirror();
    assert_eq!(calls(&dir).len(), 1);
    // Replacing the artifact deletes the marker and mirrors the new file.
    files.write(name, &mut &b"yy"[..], Some(2)).unwrap();
    files.wait_for_mirror();
    assert_eq!(calls(&dir), [expected.clone(), expected]);
    assert!(store.join(".mirrored-oracles-abc.tar.zst").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_failing_mirror_command_leaves_no_marker_and_runs_again_at_upkeep() {
    let dir = temp("mirror-fails");
    let store = dir.join("artifacts");
    fs::write(dir.join("status"), "1").unwrap();
    let files = ArtifactFiles::new(store.clone(), 1_000).with_mirror(&mirror_script(&dir), &dir);
    files
        .write("oracles-abc.tar.zst", &mut &b"x"[..], Some(1))
        .unwrap();
    files.wait_for_mirror();
    assert_eq!(calls(&dir).len(), 1);
    assert!(!store.join(".mirrored-oracles-abc.tar.zst").exists());
    // The next upkeep tries again, and once the command succeeds the marker stays.
    fs::remove_file(dir.join("status")).unwrap();
    files.mirror_pending();
    files.wait_for_mirror();
    assert_eq!(calls(&dir).len(), 2);
    assert!(store.join(".mirrored-oracles-abc.tar.zst").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_stale_mirror_marker_is_refreshed_before_expiry() {
    let dir = temp("mirror-refresh");
    let store = dir.join("artifacts");
    let mut mirror = mirror_script(&dir);
    mirror.refresh_hours.insert("cloud-target".to_owned(), 18);
    let files = ArtifactFiles::new(store.clone(), 1_000).with_mirror(&mirror, &dir);
    let name = "cloud-target-abc.tar.zst";
    files.write(name, &mut &b"x"[..], Some(1)).unwrap();
    files.wait_for_mirror();
    assert_eq!(calls(&dir).len(), 1);
    // A fresh marker is not re-mirrored.
    files.mirror_pending();
    files.wait_for_mirror();
    assert_eq!(calls(&dir).len(), 1);
    // Once the marker is older than `refresh_hours`, upkeep re-mirrors the kept pack.
    let marker = store.join(".mirrored-cloud-target-abc.tar.zst");
    let old = std::time::SystemTime::now() - std::time::Duration::from_hours(19);
    fs::File::options()
        .write(true)
        .open(&marker)
        .unwrap()
        .set_modified(old)
        .unwrap();
    files.mirror_pending();
    files.wait_for_mirror();
    assert_eq!(calls(&dir).len(), 2);
    // The refreshed marker is fresh again, so a follow-up upkeep does nothing.
    files.mirror_pending();
    files.wait_for_mirror();
    assert_eq!(calls(&dir).len(), 2);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn artifact_keep_deletes_the_oldest_of_a_kind_with_its_marker() {
    let dir = temp("keep");
    let store = dir.join("artifacts");
    let files = ArtifactFiles::new(store.clone(), 1_000)
        .with_mirror(&mirror_script(&dir), &dir)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 2)]));
    // Before now, so that each new upload is the newest.
    let start = SystemTime::UNIX_EPOCH + Duration::from_hours(400_000);
    for (minutes, key) in [(1, "a"), (2, "b"), (3, "c")] {
        let name = format!("cloud-target-{key}.tar.zst");
        files.write(&name, &mut &b"x"[..], Some(1)).unwrap();
        files.wait_for_mirror();
        set_mtime(&store.join(&name), start + Duration::from_mins(minutes));
    }
    // Another kind is not limited by it.
    files
        .write("oracles-z.tar.zst", &mut &b"x"[..], Some(1))
        .unwrap();
    files.wait_for_mirror();
    assert_eq!(
        dir_names(&store),
        [
            ".mirrored-cloud-target-b.tar.zst",
            ".mirrored-cloud-target-c.tar.zst",
            ".mirrored-oracles-z.tar.zst",
            "cloud-target-b.tar.zst",
            "cloud-target-c.tar.zst",
            "oracles-z.tar.zst",
        ]
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn an_upload_that_artifact_keep_makes_room_for_is_not_refused() {
    let dir = temp("keep-budget");
    let files = ArtifactFiles::new(dir.clone(), 10)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 2)]));
    let start = SystemTime::UNIX_EPOCH + Duration::from_hours(400_000);
    for (minutes, key) in [(1, "a"), (2, "b")] {
        let name = format!("cloud-target-{key}.tar.zst");
        files.write(&name, &mut &b"1234"[..], Some(4)).unwrap();
        set_mtime(&dir.join(&name), start + Duration::from_mins(minutes));
    }
    // 8 of 10 bytes are used, but the keep rule deletes `a` once `c` is stored, so the
    // upload needs only `b`'s 4 bytes beside it.
    files
        .write("cloud-target-c.tar.zst", &mut &b"123456"[..], Some(6))
        .unwrap();
    // A kind without a keep rule still counts every other artifact.
    let other = files.write("oracles-z.tar.zst", &mut &b"1"[..], Some(1));
    assert!(matches!(other, Err(Refused::Full(_))), "{other:?}");
    assert_eq!(
        dir_names(&dir),
        ["cloud-target-b.tar.zst", "cloud-target-c.tar.zst"]
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_pack_that_fits_the_budget_still_needs_room_beside_the_previous_pack() {
    let dir = temp("keep-filesystem");
    let previous = "cloud-target-a.tar.zst";
    let incoming = "cloud-target-b.tar.zst";
    let files = ArtifactFiles::new(dir.join("artifacts"), 10)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 1)]));
    files
        .write(previous, &mut &b"oldpack"[..], Some(7))
        .unwrap();
    let tight = files.clone().with_space_probe(|path| {
        assert!(path.ends_with("artifacts"));
        Ok(5)
    });

    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let address = server.server_addr().to_ip().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut request = server.recv().unwrap();
            let response = ignite_hub::routes::artifacts::stream(
                &mut request,
                incoming,
                true,
                |_| true,
                &tight,
            );
            request.respond(response).unwrap();
        });
        let (status, body) = send(
            address,
            "PUT",
            &format!("/artifacts/{incoming}"),
            None,
            b"newpak",
        );
        let reply: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(status, 507);
        assert_eq!(
            reply["error"],
            "artifact filesystem is full: the temporary upload needs at least 6 B and the filesystem has 5 B available"
        );
    });

    // A stream without Content-Length can also reach the limit while replacing a pack.
    let streamed = tight.write(previous, &mut &b"newpak"[..], None);
    assert!(matches!(streamed, Err(Refused::Full(message)) if message.contains("filesystem")));
    assert_eq!(read_artifact(&tight, previous), b"oldpack");
    assert_eq!(fs::read_dir(dir.join("artifacts")).unwrap().count(), 1);

    // Once there is room, a retry can publish the new pack and retire the old one.
    files.write(incoming, &mut &b"newpak"[..], Some(6)).unwrap();
    assert_eq!(artifact_names(&files), [incoming]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn shedding_deletes_old_artifacts_but_keeps_the_newest_of_each_kind() {
    let dir = temp("shed");
    let files = ArtifactFiles::new(dir.clone(), u64::MAX);
    let start = SystemTime::UNIX_EPOCH + Duration::from_hours(400_000);
    let now = Timestamp::from_millis(
        i64::try_from(
            (start + Duration::from_hours(72))
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        )
        .unwrap(),
    );
    // Hours after `start` that each was uploaded.
    for (hours, name) in [
        (0, "cloud-target-a.tar.zst"),
        (24, "cloud-target-b.tar.zst"),
        (60, "cloud-target-c.tar.zst"),
        (70, "cloud-target-d.tar.zst"),
        (0, "oracles-z.tar.zst"),
    ] {
        files.write(name, &mut &b"1234"[..], Some(4)).unwrap();
        set_mtime(&dir.join(name), start + Duration::from_hours(hours));
    }

    let deleted = files.shed(now, 86_400.0).unwrap();

    // `c` is older than the newest but less than a day old; `oracles-z` is old but the only one
    // of its kind.
    assert_eq!(
        deleted,
        ["cloud-target-a.tar.zst", "cloud-target-b.tar.zst"]
    );
    assert_eq!(
        artifact_names(&files),
        [
            "cloud-target-c.tar.zst",
            "cloud-target-d.tar.zst",
            "oracles-z.tar.zst"
        ]
    );
    let _ = fs::remove_dir_all(dir);
}

/// Yields `first`, then once `io::copy` has written it and asks for more, signals `started`
/// and blocks on `release` before yielding `rest` (or EOF).
struct BlockingReader {
    first: Vec<u8>,
    rest: Vec<u8>,
    started: Option<mpsc::Sender<()>>,
    release: Option<mpsc::Receiver<()>>,
}

impl BlockingReader {
    fn new(first: &[u8], rest: &[u8]) -> (Self, mpsc::Receiver<()>, mpsc::Sender<()>) {
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let reader = Self {
            first: first.to_vec(),
            rest: rest.to_vec(),
            started: Some(started_tx),
            release: Some(release_rx),
        };
        (reader, started_rx, release_tx)
    }
}

impl Read for BlockingReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let source = if self.first.is_empty() {
            if let Some(started) = self.started.take() {
                let _ = started.send(());
            }
            if let Some(release) = self.release.take() {
                let _ = release.recv();
            }
            &mut self.rest
        } else {
            &mut self.first
        };
        let n = source.len().min(buf.len());
        buf[..n].copy_from_slice(&source[..n]);
        source.drain(..n);
        Ok(n)
    }
}

fn read_artifact(files: &ArtifactFiles, name: &str) -> Vec<u8> {
    let (mut file, size) = files.open(name).unwrap();
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).unwrap();
    assert_eq!(contents.len() as u64, size);
    contents
}

fn artifact_names(files: &ArtifactFiles) -> Vec<String> {
    files.list().unwrap().into_iter().map(|a| a.name).collect()
}

fn dir_names(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn set_mtime(path: &std::path::Path, time: SystemTime) {
    fs::File::options()
        .append(true)
        .open(path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

#[test]
fn small_upload_succeeds_during_overlapping_pack_replacement() {
    let dir = temp("overlap-rotation");
    let store = dir.join("artifacts");
    let files = ArtifactFiles::new(store.clone(), 16)
        .with_mirror(&mirror_script(&dir), &dir)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 1)]));
    let (old_pack, new_pack) = ("cloud-target-a.tar.zst", "cloud-target-b.tar.zst");
    let start = SystemTime::UNIX_EPOCH + Duration::from_hours(400_000);
    files
        .write(old_pack, &mut &b"oldpack"[..], Some(7))
        .unwrap();
    files.wait_for_mirror();
    set_mtime(&store.join(old_pack), start);
    files
        .write("other-base.tar.zst", &mut &b"x"[..], Some(1))
        .unwrap();

    // Replacing the 7-byte pack with a 9-byte pack puts 16 physical bytes on disk once 8
    // bytes of the temp file arrive, plus 1 byte still to write (17 > 16 budget).
    let (mut reader, started, release) = BlockingReader::new(b"12345678", b"9");
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let address = server.server_addr().to_ip().unwrap();
    std::thread::scope(|scope| {
        let replacing = scope.spawn(|| files.write(new_pack, &mut reader, Some(9)));
        started.recv().unwrap();
        assert_eq!(read_artifact(&files, old_pack), b"oldpack");

        // A small report fits beside either version (max(7, 9) + 1 + 2 = 12 <= 16) and
        // succeeds through the HTTP route without manual resubmission.
        let route = scope.spawn(|| {
            let mut req = server.recv().unwrap();
            let res = ignite_hub::routes::artifacts::stream(
                &mut req,
                "phase-report-1.tar.zst",
                true,
                |_| true,
                &files,
            );
            req.respond(res).unwrap();
        });
        let (status, _) = send(
            address,
            "PUT",
            "/artifacts/phase-report-1.tar.zst",
            None,
            b"ok",
        );
        route.join().unwrap();
        assert_eq!(status, 200);

        // Exceeding the budget beside the incoming 9-byte pack is refused (9 + 1 + 2 + 5 > 16).
        let too_big = files.write("phase-report-big.tar.zst", &mut &b"12345"[..], Some(5));
        assert!(matches!(too_big, Err(Refused::Full(_))), "{too_big:?}");

        // Disk checks still count all physical bytes, including the 1 byte left to write.
        let tight = files.clone().with_space_probe(|_| Ok(2));
        let disk_full = tight.write("phase-report-disk.tar.zst", &mut &b"12"[..], Some(2));
        assert!(
            matches!(disk_full, Err(Refused::Full(ref m)) if m.contains("filesystem")),
            "{disk_full:?}"
        );
        release.send(()).unwrap();
        assert_eq!(replacing.join().unwrap().unwrap(), 9);
    });
    files.wait_for_mirror();
    assert_eq!(
        artifact_names(&files),
        [
            "cloud-target-b.tar.zst",
            "other-base.tar.zst",
            "phase-report-1.tar.zst"
        ]
    );
    assert!(!store.join(old_pack).exists());
    assert!(!store.join(".mirrored-cloud-target-a.tar.zst").exists());
    assert!(store.join(".mirrored-cloud-target-b.tar.zst").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn interrupted_replacement_keeps_previous_pack_and_releases_reservation() {
    let dir = temp("overlap-interrupted");
    let files = ArtifactFiles::new(dir.clone(), 10)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 1)]));
    let (old_pack, new_pack) = ("cloud-target-a.tar.zst", "cloud-target-b.tar.zst");
    files.write(old_pack, &mut &b"oldpak"[..], Some(6)).unwrap();

    let (mut reader, started, release) = BlockingReader::new(b"12345", b"");
    std::thread::scope(|scope| {
        let replacing = scope.spawn(|| files.write(new_pack, &mut reader, Some(9)));
        started.recv().unwrap();
        files
            .write("phase-report-1.tar.zst", &mut &b"a"[..], Some(1))
            .unwrap();
        let blocked = files.write("phase-report-2.tar.zst", &mut &b"b"[..], Some(1));
        assert!(matches!(blocked, Err(Refused::Full(_))), "{blocked:?}");
        release.send(()).unwrap();
        let result = replacing.join().unwrap();
        assert!(
            matches!(
                result,
                Err(Refused::Short {
                    expected: 9,
                    received: 5
                })
            ),
            "{result:?}"
        );
    });
    assert_eq!(read_artifact(&files, old_pack), b"oldpak");
    files
        .write("phase-report-2.tar.zst", &mut &b"123"[..], Some(3))
        .unwrap();
    assert_eq!(
        dir_names(&dir),
        [
            "cloud-target-a.tar.zst",
            "phase-report-1.tar.zst",
            "phase-report-2.tar.zst"
        ]
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn concurrent_admissions_and_truly_full_storage_keep_the_hard_budget() {
    // 1. Truly full storage without replacement credit rejects a small upload.
    let dir = temp("concurrent-full");
    let files = ArtifactFiles::new(dir.clone(), 10);
    files
        .write("oracles-a.tar.zst", &mut &b"123456"[..], Some(6))
        .unwrap();
    let (mut reader, started, release) = BlockingReader::new(b"12", b"34");
    std::thread::scope(|scope| {
        let uploading = scope.spawn(|| files.write("oracles-b.tar.zst", &mut reader, Some(4)));
        started.recv().unwrap();
        let refused = files.write("phase-report-1.tar.zst", &mut &b"x"[..], Some(1));
        assert!(matches!(refused, Err(Refused::Full(_))), "{refused:?}");
        release.send(()).unwrap();
        assert_eq!(uploading.join().unwrap().unwrap(), 4);
    });
    let _ = fs::remove_dir_all(dir);

    // 2. Concurrent uploads without Content-Length are re-checked at commit.
    let dir = temp("concurrent-race");
    let files = ArtifactFiles::new(dir.clone(), 10);
    let (mut streamed, started, release) = BlockingReader::new(b"12", b"34");
    std::thread::scope(|scope| {
        let unmeasured = scope.spawn(|| files.write("other-a.tar.zst", &mut streamed, None));
        started.recv().unwrap();
        files
            .write("other-b.tar.zst", &mut &b"1234567"[..], Some(7))
            .unwrap();
        release.send(()).unwrap();
        let outcome = unmeasured.join().unwrap();
        assert!(matches!(outcome, Err(Refused::Full(_))), "{outcome:?}");
    });
    assert_eq!(artifact_names(&files), ["other-b.tar.zst"]);
    let _ = fs::remove_dir_all(dir);

    // 3. Concurrent keep-2 replacements cannot race past the budget.
    let dir = temp("concurrent-keep2");
    let files = ArtifactFiles::new(dir.clone(), 10)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 2)]));
    let start = SystemTime::UNIX_EPOCH + Duration::from_hours(400_000);
    for (minutes, key) in [(1, "a"), (2, "b")] {
        let name = format!("cloud-target-{key}.tar.zst");
        files.write(&name, &mut &b"1234"[..], Some(4)).unwrap();
        set_mtime(&dir.join(&name), start + Duration::from_mins(minutes));
    }
    let (mut reader, started, release) = BlockingReader::new(b"123", b"456");
    std::thread::scope(|scope| {
        let first = scope.spawn(|| files.write("cloud-target-c.tar.zst", &mut reader, Some(6)));
        started.recv().unwrap();
        let second = files.write("cloud-target-d.tar.zst", &mut &b"123456"[..], Some(6));
        assert!(matches!(second, Err(Refused::Full(_))), "{second:?}");
        release.send(()).unwrap();
        assert_eq!(first.join().unwrap().unwrap(), 6);
    });
    assert_eq!(
        artifact_names(&files),
        ["cloud-target-b.tar.zst", "cloud-target-c.tar.zst"]
    );
    let _ = fs::remove_dir_all(dir);
}
