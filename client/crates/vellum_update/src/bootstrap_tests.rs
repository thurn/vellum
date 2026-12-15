//! Unit tests for first-launch bootstrap downloads.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::Cursor;

use ed25519_dalek::{Signer, SigningKey};

use super::*;
use crate::fetch::Response;
use crate::key::PublicKey;

struct StubHttp {
    routes: HashMap<String, (u16, Vec<u8>)>,
}

impl Http for StubHttp {
    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        match self.routes.get(request.url) {
            Some((200, bytes)) => {
                if request.from > 0 {
                    let start = request.from as usize;
                    if start >= bytes.len() {
                        return Ok(Response {
                            status: 416,
                            etag: None,
                            body: Box::new(Cursor::new(Vec::new())),
                        });
                    }
                    return Ok(Response {
                        status: 206,
                        etag: None,
                        body: Box::new(Cursor::new(bytes[start..].to_vec())),
                    });
                }
                Ok(Response {
                    status: 200,
                    etag: None,
                    body: Box::new(Cursor::new(bytes.clone())),
                })
            }
            Some((status, bytes)) => Ok(Response {
                status: *status,
                etag: None,
                body: Box::new(Cursor::new(bytes.clone())),
            }),
            None => Ok(Response {
                status: 404,
                etag: None,
                body: Box::new(Cursor::new(Vec::new())),
            }),
        }
    }
}

struct InterruptedDownload {
    http: StubHttp,
    raw_url: String,
    copy_requested: Cell<bool>,
    raw_offsets: RefCell<Vec<u64>>,
}

impl Http for InterruptedDownload {
    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        if request.url.strip_suffix(".zst") == Some(self.raw_url.as_str())
            && !self.copy_requested.replace(true)
        {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let mut response = self.http.get(request)?;
        if request.url == self.raw_url {
            self.raw_offsets.borrow_mut().push(request.from);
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

fn sign_manifest(key: &SigningKey, key_id: [u8; 8], body: &[u8]) -> (PublicKey, Vec<u8>) {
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
        copy_requested: Cell::new(false),
        raw_offsets: RefCell::new(Vec::new()),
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
    assert_eq!(*http.raw_offsets.borrow(), [0, 8]);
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
