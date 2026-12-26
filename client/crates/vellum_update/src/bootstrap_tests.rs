//! Unit tests for first-launch bootstrap downloads.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use ed25519_dalek::{Signer, SigningKey};

use super::*;
use crate::fetch::Response;
use crate::key::PublicKey;

pub(crate) struct StubHttp {
    pub(crate) routes: HashMap<String, (u16, Vec<u8>)>,
}

impl Http for StubHttp {
    fn pause(&self, _wait: Duration) {}

    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        match self.routes.get(request.url) {
            Some((200, bytes)) => {
                if request.from > 0 {
                    let start = request.from as usize;
                    if start >= bytes.len() {
                        return Ok(Response {
                            status: 416,
                            etag: None,
                            length: None,
                            body: Box::new(Cursor::new(Vec::new())),
                        });
                    }
                    return Ok(Response {
                        status: 206,
                        etag: None,
                        length: None,
                        body: Box::new(Cursor::new(bytes[start..].to_vec())),
                    });
                }
                Ok(Response {
                    status: 200,
                    etag: None,
                    length: None,
                    body: Box::new(Cursor::new(bytes.clone())),
                })
            }
            Some((status, bytes)) => Ok(Response {
                status: *status,
                etag: None,
                length: None,
                body: Box::new(Cursor::new(bytes.clone())),
            }),
            None => Ok(Response {
                status: 404,
                etag: None,
                length: None,
                body: Box::new(Cursor::new(Vec::new())),
            }),
        }
    }
}

struct InterruptedDownload {
    http: StubHttp,
    raw_url: String,
    copy_requested: AtomicBool,
    raw_offsets: Mutex<Vec<u64>>,
}

impl Http for InterruptedDownload {
    fn pause(&self, _wait: Duration) {}

    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        if request.url.strip_suffix(".zst") == Some(self.raw_url.as_str())
            && !self.copy_requested.swap(true, Ordering::Relaxed)
        {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let mut response = self.http.get(request)?;
        if request.url == self.raw_url {
            self.raw_offsets.lock().unwrap().push(request.from);
            if request.from == 0 {
                response.body = Box::new(response.body.take(8).chain(Timeout));
            }
        }
        Ok(response)
    }
}

struct Timeout;

impl Read for Timeout {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::TimedOut.into())
    }
}

pub(crate) fn sign_manifest(
    key: &SigningKey,
    key_id: [u8; 8],
    body: &[u8],
) -> (PublicKey, Vec<u8>) {
    use base64_encode as b64;
    let pubkey = PublicKey {
        id: key_id,
        key: key.verifying_key(),
    };
    let sig = key.sign(body);
    let mut sig_blob = Vec::with_capacity(74);
    sig_blob.extend_from_slice(b"Ed");
    sig_blob.extend_from_slice(&key_id);
    sig_blob.extend_from_slice(&sig.to_bytes());

    let trusted_comment = "trusted comment: test";
    let mut global_input = Vec::new();
    global_input.extend_from_slice(&sig.to_bytes());
    global_input.extend_from_slice(b"test");
    let global_sig = key.sign(&global_input);

    let text = format!(
        "untrusted comment: test\n{}\n{trusted_comment}\n{}\n",
        b64(&sig_blob),
        b64(&global_sig.to_bytes())
    );
    (pubkey, text.into_bytes())
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[test]
fn retries_and_resumes_a_first_launch_download() {
    let dir = tempfile::tempdir().unwrap();
    let layout = Layout::new(dir.path());
    let signing = SigningKey::from_bytes(&[7u8; 32]);
    let payload = b"fake-game-library-bytes".to_vec();
    let sha256 = hash_bytes(&payload);
    let commit = "1111111111111111111111111111111111111111";
    let manifest_json = format!(
        r#"{{"format":1,"serial":5,"sha":"{commit}","built_at":"2026-12-14T00:00:00Z","platform":"macos-arm64","interface":[2,7],"save_format":1,"bad":[],"files":[{{"path":"libvellum_game.dylib","size":{},"sha256":"{sha256}","group":"base"}}]}}"#,
        payload.len()
    );
    let (pubkey, sig) = sign_manifest(&signing, [1, 2, 3, 4, 5, 6, 7, 8], manifest_json.as_bytes());

    let origin = "https://updates.example";
    let mut routes = HashMap::new();
    routes.insert(
        format!("{origin}/channel/public/macos-arm64.json"),
        (200, manifest_json.into_bytes()),
    );
    routes.insert(
        format!("{origin}/channel/public/macos-arm64.json.sig"),
        (200, sig),
    );
    let raw_url = format!("{origin}/files/{sha256}");
    routes.insert(raw_url.clone(), (200, payload.clone()));
    let http = InterruptedDownload {
        http: StubHttp { routes },
        raw_url,
        copy_requested: AtomicBool::new(false),
        raw_offsets: Mutex::new(Vec::new()),
    };

    let config = BootstrapConfig {
        origin: origin.to_owned(),
        channel: "public".to_owned(),
        platform: "macos-arm64".to_owned(),
        interface_major: 2,
        keys: Keys::one(pubkey),
        layout: layout.clone(),
    };
    let cancel = AtomicBool::new(false);
    let mut stages = Vec::new();
    let installed = bootstrap(&config, &http, &cancel, &mut |stage| {
        stages.push(stage);
    })
    .expect("bootstrap should succeed");

    assert_eq!(installed, commit);
    assert_eq!(*http.raw_offsets.lock().unwrap(), [0, 8]);
    assert!(matches!(stages.first(), Some(BootstrapStage::Checking)));
    assert!(matches!(stages.last(), Some(BootstrapStage::Installing)));
    let current = Current::read(&layout.current_file())
        .unwrap()
        .expect("current.json written");
    assert_eq!(current.current, commit);
    assert_eq!(current.serial, 5);
    assert_eq!(current.channel, "public");
    assert_eq!(
        std::fs::read(layout.version(commit).join("libvellum_game.dylib")).unwrap(),
        payload
    );
}

#[test]
fn respects_cancel_flag() {
    let dir = tempfile::tempdir().unwrap();
    let config = BootstrapConfig {
        origin: "https://updates.example".to_owned(),
        channel: "public".to_owned(),
        platform: "macos-arm64".to_owned(),
        interface_major: 2,
        keys: Keys::default(),
        layout: Layout::new(dir.path()),
    };
    let cancel = AtomicBool::new(true);
    let err = bootstrap(
        &config,
        &StubHttp {
            routes: HashMap::new(),
        },
        &cancel,
        &mut |_| {},
    )
    .unwrap_err();
    assert_eq!(err, BootstrapError::Cancelled);
}

/// Answers as `stub` does and records every address, but holds each answer to a file until
/// `want` file requests are under way at once, so that a download one file at a time never
/// finishes.
struct Gathering {
    stub: StubHttp,
    want: usize,
    asked: Mutex<(usize, Vec<String>)>,
    all_asked: std::sync::Condvar,
}

impl Http for Gathering {
    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        let mut asked = self.asked.lock().unwrap();
        asked.1.push(request.url.to_owned());
        if request.url.contains("/files/") {
            asked.0 += 1;
            self.all_asked.notify_all();
            // A timeout here only catches a hang.
            let (asked, waited) = self
                .all_asked
                .wait_timeout_while(asked, std::time::Duration::from_secs(60), |asked| {
                    asked.0 < self.want
                })
                .unwrap();
            assert!(!waited.timed_out(), "only {} files asked for", asked.0);
        }
        self.stub.get(request)
    }
}

#[test]
fn a_first_launch_downloads_its_files_at_once_and_skips_absent_copies() {
    let dir = tempfile::tempdir().unwrap();
    let layout = Layout::new(dir.path());
    let signing = SigningKey::from_bytes(&[7u8; 32]);
    let origin = "https://updates.example";
    let commit = "1111111111111111111111111111111111111111";
    let files: Vec<(String, Vec<u8>)> = (0..4u8)
        .map(|i| {
            let path = if i == 0 {
                "libvellum_game.dylib".to_owned()
            } else {
                format!("assets/{i}.bin")
            };
            (path, vec![i; 300])
        })
        .collect();
    let mut routes = HashMap::new();
    let listed: Vec<String> = files
        .iter()
        .map(|(path, contents)| {
            let sha256 = hash_bytes(contents);
            routes.insert(format!("{origin}/files/{sha256}"), (200, contents.clone()));
            format!(
                r#"{{"path":"{path}","size":{},"sha256":"{sha256}","group":"base","zst":false}}"#,
                contents.len()
            )
        })
        .collect();
    let manifest_json = format!(
        r#"{{"format":1,"serial":5,"sha":"{commit}","built_at":"2026-12-14T00:00:00Z","platform":"macos-arm64","interface":[2,7],"save_format":1,"bad":[],"files":[{}]}}"#,
        listed.join(",")
    );
    let (pubkey, sig) = sign_manifest(&signing, [1, 2, 3, 4, 5, 6, 7, 8], manifest_json.as_bytes());
    routes.insert(
        format!("{origin}/channel/public/macos-arm64.json"),
        (200, manifest_json.into_bytes()),
    );
    routes.insert(
        format!("{origin}/channel/public/macos-arm64.json.sig"),
        (200, sig),
    );
    let http = Gathering {
        stub: StubHttp { routes },
        want: PARALLEL,
        asked: Mutex::new((0, Vec::new())),
        all_asked: std::sync::Condvar::new(),
    };
    let config = BootstrapConfig {
        origin: origin.to_owned(),
        channel: "public".to_owned(),
        platform: "macos-arm64".to_owned(),
        interface_major: 2,
        keys: Keys::one(pubkey),
        layout: layout.clone(),
    };
    let mut stages = Vec::new();
    let installed = bootstrap(&config, &http, &AtomicBool::new(false), &mut |stage| {
        stages.push(stage);
    })
    .expect("bootstrap should succeed");

    assert_eq!(installed, commit);
    for (path, contents) in &files {
        assert_eq!(
            std::fs::read(layout.version(commit).join(path)).unwrap(),
            *contents
        );
    }
    let asked = &http.asked.lock().unwrap().1;
    assert_eq!(asked.len(), http.stub.routes.len());
    #[allow(
        clippy::iter_over_hash_type,
        reason = "every route is checked; the order only picks which missing one is reported"
    )]
    for url in http.stub.routes.keys() {
        assert!(asked.contains(url), "{url} missing from {asked:?}");
    }
    assert!(stages.contains(&BootstrapStage::Downloading {
        downloaded_bytes: 1200,
        total_bytes: 1200,
        files_done: 4,
        files_total: 4,
    }));
}

/// Serves one file's compressed copy a few bytes at a time, and says how long it is.
struct Trickling {
    stub: StubHttp,
    copy_url: String,
}

struct Slowly<R>(R);

impl<R: Read> Read for Slowly<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let most = buffer.len().min(8 << 10);
        self.0.read(&mut buffer[..most])
    }
}

impl Http for Trickling {
    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        let mut response = self.stub.get(request)?;
        if request.url == self.copy_url {
            response.length = Some(self.stub.routes[&self.copy_url].1.len() as u64);
            response.body = Box::new(Slowly(response.body));
        }
        Ok(response)
    }
}

/// A compressed copy half the size of its file once filled half the progress bar and then jumped
/// to the end.
#[test]
fn a_compressed_download_fills_the_progress_bar_evenly() {
    let dir = tempfile::tempdir().unwrap();
    let layout = Layout::new(dir.path());
    let origin = "https://example.test";
    let commit = "0123456789012345678901234567890123456789";
    let mut noise = 1_u32;
    let contents: Vec<u8> = (0..400_000)
        .map(|_| {
            noise ^= noise << 13;
            noise ^= noise >> 17;
            noise ^= noise << 5;
            (noise >> 28) as u8
        })
        .collect();
    let copy = ruzstd::encoding::compress_to_vec(
        contents.as_slice(),
        ruzstd::encoding::CompressionLevel::Fastest,
    );
    assert!(copy.len() * 3 < contents.len() * 2, "{} bytes", copy.len());
    let sha256 = hex(Sha256::digest(&contents).as_slice());
    let signing = SigningKey::from_bytes(&[7; 32]);
    let manifest_json = format!(
        r#"{{"format":1,"serial":5,"sha":"{commit}","built_at":"2026-12-14T00:00:00Z","platform":"macos-arm64","interface":[2,7],"save_format":1,"bad":[],"files":[{{"path":"data","size":{},"sha256":"{sha256}","group":"base"}}]}}"#,
        contents.len()
    );
    let (pubkey, sig) = sign_manifest(&signing, [1, 2, 3, 4, 5, 6, 7, 8], manifest_json.as_bytes());
    let copy_url = format!("{origin}/files/{sha256}.zst");
    let channel = format!("{origin}/channel/public/macos-arm64.json");
    let http = Trickling {
        stub: StubHttp {
            routes: HashMap::from([
                (channel.clone(), (200, manifest_json.into_bytes())),
                (format!("{channel}.sig"), (200, sig)),
                (copy_url.clone(), (200, copy)),
            ]),
        },
        copy_url,
    };
    let config = BootstrapConfig {
        origin: origin.to_owned(),
        channel: "public".to_owned(),
        platform: "macos-arm64".to_owned(),
        interface_major: 2,
        keys: Keys::one(pubkey),
        layout,
    };
    let mut shown = vec![0];
    bootstrap(&config, &http, &AtomicBool::new(false), &mut |stage| {
        if let BootstrapStage::Downloading {
            downloaded_bytes, ..
        } = stage
        {
            shown.push(downloaded_bytes);
        }
    })
    .expect("bootstrap should succeed");
    let whole = contents.len() as u64;
    assert_eq!(shown.last(), Some(&whole));
    for pair in shown.windows(2) {
        assert!(
            pair[0] <= pair[1] && pair[1] - pair[0] < whole / 8,
            "{pair:?} of {whole}"
        );
    }
}
