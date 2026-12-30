use std::sync::{Arc, Mutex};

use super::*;
use crate::hubclient::tests::FakeHttpHub;

fn scratch(name: &str) -> PathBuf {
    let dir = ignite_core::test_files::temp_dir().join(format!("cloud-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

const REPLY: &str = r#"{
    "session": "cse_01AbCdEfGhIjKlMnOpQrStUv",
    "ticket": "T1.2",
    "machine": "cloud-cse_01AbCdEfGhIjKlMnOpQrStUv",
    "work_token": "igcw_00ff",
    "work_expires_at": "2026-12-02T00:00:00Z",
    "report_token": "igcr_00ff",
    "report_expires_at": "2026-12-02T02:00:00Z"
}"#;

#[test]
fn the_folder_comes_from_the_environment_or_run() {
    let named = CloudDir::from_env(|name| {
        (name == CLOUD_DIR_VARIABLE).then(|| "/tmp/elsewhere".to_owned())
    });
    assert_eq!(named.file(), Path::new("/tmp/elsewhere/session.json"));
    assert_eq!(
        CloudDir::from_env(|_| None).path,
        Path::new("/run/ignite-cloud")
    );
}

#[test]
fn an_exchanged_session_is_saved_where_only_its_owner_reads_it() {
    let hub = FakeHttpHub::start(|method, url, body| {
        if method == "POST" && url == "/cloud/v1/exchange" && body.contains("\"code\":\"igcx_1\"") {
            (200, REPLY.to_owned())
        } else {
            (401, "{}".to_owned())
        }
    });
    let listener = format!("http://127.0.0.1:{}/", hub.port);
    let session = exchange(&listener, " igcx_1\n").unwrap();
    assert_eq!(session.listener, format!("http://127.0.0.1:{}", hub.port));
    assert_eq!(session.tokens.ticket.as_str(), "T1.2");
    assert_eq!(
        session.url("/tickets/T1"),
        format!("http://127.0.0.1:{}/cloud/v1/tickets/T1", hub.port)
    );

    let dir = CloudDir {
        path: scratch("save"),
    };
    assert_eq!(dir.load().unwrap(), None);
    dir.save(&session).unwrap();
    dir.save(&session).unwrap();
    assert_eq!(dir.load().unwrap(), Some(session));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&dir.file()), 0o600);
        assert_eq!(mode(&dir.path), 0o700);
    }
}

#[test]
fn a_refused_code_says_why_it_may_have_been_refused() {
    let hub = FakeHttpHub::start(|_, _, _| (401, "{}".to_owned()));
    let error = exchange(&format!("http://127.0.0.1:{}", hub.port), "igcx_2").unwrap_err();
    assert!(error.to_string().contains("refused the code"), "{error}");
}

#[test]
fn a_refused_token_says_what_the_hub_said() {
    let said = super::token_refusal(r#"{"error":"this session landed T1"}"#);
    assert_eq!(
        said,
        "the hub refused the session's token: this session landed T1"
    );
    assert!(super::token_refusal("{}").contains("may have landed"));
}

#[test]
fn a_broken_session_file_is_an_error_not_a_missing_session() {
    let dir = CloudDir {
        path: scratch("broken"),
    };
    std::fs::create_dir_all(&dir.path).unwrap();
    std::fs::write(dir.file(), "not json").unwrap();
    assert!(dir.load().is_err());
}

/// A cloud listener behind TLS with the certificate of `localhost` in
/// `tests/fixtures/cloud-tls`, which the test authority `ca.pem` there signed. The operating
/// system trusts that authority only where `SSL_CERT_FILE` names it, which Linux honors. It
/// answers the exchange with [`REPLY`] and a tell with a made tell, and keeps each request's
/// head.
struct TlsHub {
    port: u16,
    heads: Arc<Mutex<Vec<String>>>,
}

impl TlsHub {
    fn start() -> TlsHub {
        use rustls::pki_types::pem::PemObject as _;
        use rustls::pki_types::{CertificateDer, PrivateKeyDer};
        let certs = CertificateDer::pem_slice_iter(include_bytes!(
            "../tests/fixtures/cloud-tls/localhost.pem"
        ))
        .collect::<std::result::Result<Vec<_>, _>>()
        .unwrap();
        let key = PrivateKeyDer::from_pem_slice(include_bytes!(
            "../tests/fixtures/cloud-tls/localhost.key"
        ))
        .unwrap();
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = Arc::new(
            rustls::ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(certs, key)
                .unwrap(),
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let heads = Arc::new(Mutex::new(Vec::new()));
        let seen = heads.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                let connection = rustls::ServerConnection::new(config.clone()).unwrap();
                let mut tls = rustls::StreamOwned::new(connection, stream);
                // A client that refuses the certificate ends the handshake, and the read fails.
                answer(&mut tls, &seen);
            }
        });
        TlsHub { port, heads }
    }
}

/// Reads one request from `stream`, adds its head to `seen` and answers it; does nothing more
/// once the connection fails. The head is added before the answer is written, so a client that
/// has its answer always finds its request in `seen`.
fn answer(
    stream: &mut (impl std::io::Read + std::io::Write),
    seen: &Mutex<Vec<String>>,
) -> Option<()> {
    let mut request = Vec::new();
    let mut byte = [0u8; 1];
    while !request.ends_with(b"\r\n\r\n") {
        if stream.read(&mut byte).ok()? == 0 {
            return None;
        }
        request.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&request).into_owned();
    let length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())?
        })
        .unwrap_or(0);
    let mut body = vec![0u8; length];
    stream.read_exact(&mut body).ok()?;
    let exchange = head.contains("/exchange ");
    seen.lock().unwrap().push(head);
    let reply = if exchange {
        REPLY
    } else {
        r#"{"refused": false, "text": "told"}"#
    };
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{reply}",
        reply.len()
    );
    stream.write_all(response.as_bytes()).ok()?;
    stream.flush().ok()?;
    Some(())
}

/// The test authority is in no system's trust store, so the exchange refuses the listener's
/// certificate before the code is sent.
#[test]
fn a_listener_whose_certificate_the_system_does_not_trust_is_refused() {
    let hub = TlsHub::start();
    let error = exchange(&format!("https://localhost:{}", hub.port), "igcx_1").unwrap_err();
    assert!(matches!(error, Error::Unreachable(_)), "{error:?}");
    assert!(
        error.to_string().to_lowercase().contains("certificate"),
        "{error}"
    );
    assert!(hub.heads.lock().unwrap().is_empty());
}

/// Run by [`the_system_trust_store_decides_which_listeners_are_trusted`] in a process whose
/// `SSL_CERT_FILE` names the test authority, which Linux's trust store then holds alone.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "run in a process of its own with SSL_CERT_FILE naming the test authority"]
fn trusted_listener_in_a_process_of_its_own() {
    let hub = TlsHub::start();
    let session = exchange(&format!("https://localhost:{}", hub.port), "igcx_1").unwrap();
    let cloud = crate::cloud_hub::CloudHub::new(session);
    let told = cloud
        .tell(&ignite_core::protocol::tell::CloudTell {
            args: vec!["T1".to_owned(), "hello".to_owned()],
        })
        .unwrap();
    assert_eq!(told.text, "told");
    let heads = hub.heads.lock().unwrap().clone();
    assert!(
        heads[0].starts_with("POST /cloud/v1/exchange "),
        "{heads:?}"
    );
    assert!(heads[1].contains("Bearer igcw_00ff"), "{heads:?}");

    // The certificate names `localhost`, so the same listener at its address is refused.
    let error = exchange(&format!("https://127.0.0.1:{}", hub.port), "igcx_1").unwrap_err();
    assert!(
        error.to_string().to_lowercase().contains("certificate"),
        "{error}"
    );
    println!("TRUSTED-OK");
}

/// On Linux the platform verifier reads the trust store that `SSL_CERT_FILE` names, so a
/// process that trusts the test authority exchanges a code and sends the work token to the
/// listener, and still refuses a certificate for another host name. macOS and Windows have no
/// such variable, so there only the refusal of an untrusted authority is tested.
#[cfg(target_os = "linux")]
#[test]
fn the_system_trust_store_decides_which_listeners_are_trusted() {
    let ca = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cloud-tls/ca.pem");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "cloud::tests::trusted_listener_in_a_process_of_its_own",
            "--ignored",
            "--nocapture",
        ])
        .env("SSL_CERT_FILE", ca)
        .env_remove("SSL_CERT_DIR")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("TRUSTED-OK"),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A cloud session's hub on the fake listener at `port`, retrying without pauses.
pub(crate) fn cloud_hub(port: u16) -> crate::cloud_hub::CloudHub {
    cloud_hub_for(port, "T1.2".parse().unwrap())
}

pub(crate) fn cloud_hub_for(
    port: u16,
    ticket: ignite_core::ids::TicketId,
) -> crate::cloud_hub::CloudHub {
    let mut session = CloudSessionFile {
        listener: format!("http://127.0.0.1:{port}"),
        tokens: serde_json::from_str(REPLY).unwrap(),
        transcript: None,
    };
    session.tokens.ticket = ticket;
    let mut hub = crate::cloud_hub::CloudHub::new(session);
    hub.retry_pause = std::time::Duration::ZERO;
    hub
}

/// The answer of a hub whose database was busy before the route changed anything.
fn busy() -> (u16, String) {
    let failure = ignite_core::protocol::cloud::CloudFailure {
        error: "the hub's database is busy".to_owned(),
        retryable: true,
    };
    (503, serde_json::to_string(&failure).unwrap())
}

/// Answers the requests to `FakeHttpHub` in turn from `answers`, repeating the last.
fn in_turn(answers: Vec<(u16, String)>) -> impl Fn(&str, &str, &str) -> (u16, String) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    move |_, _, _| {
        let index = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        answers[index.min(answers.len() - 1)].clone()
    }
}

/// A claim that met a busy database, or whose answer was lost, is sent again with the same
/// session's token until the hub answers it.
#[test]
fn a_claim_is_sent_again_with_the_same_session_until_the_hub_answers() {
    use ignite_core::traits::Hub as _;
    let brief = ignite_core::protocol::hub::TicketBrief {
        companions: Vec::new(),
        ticket: crate::claim::fakes::ticket("T1.2", "Cloud work", ""),
        needs: Vec::new(),
        saved_branch: None,
        codex_handoff: None,
        attachments: Vec::new(),
        epic_design: None,
        repair_target: None,
    };
    let hub = FakeHttpHub::start(in_turn(vec![
        busy(),
        (502, "Bad Gateway".to_owned()),
        (200, serde_json::to_string(&brief).unwrap()),
    ]));
    let claim = ignite_core::protocol::hub::Claim {
        ticket: "T1.2".parse().unwrap(),
        machine: "cloud-cse_01AbCdEfGhIjKlMnOpQrStUv".parse().unwrap(),
        session: "cse_01AbCdEfGhIjKlMnOpQrStUv".parse().unwrap(),
        tree: "checkout".parse().unwrap(),
        code: None,
    };
    let answered = cloud_hub(hub.port).claim(&claim).unwrap();
    assert_eq!(answered.ticket.id.as_str(), "T1.2");
    let seen = hub.seen.lock().unwrap();
    assert_eq!(seen.len(), 3);
    for request in seen.iter() {
        assert_eq!(request.url, "/cloud/v1/claim");
        assert_eq!(request.authorization.as_deref(), Some("Bearer igcw_00ff"));
    }
}

/// A bundle is sent again only after the hub's explicit answer that its database was busy
/// before it counted or pushed anything.
#[test]
fn a_bundle_is_sent_again_only_after_a_retryable_answer() {
    let stored = r#"{"saved": "refs/ignite/tickets/T1.2", "bytes": 6}"#;
    let hub = FakeHttpHub::start(in_turn(vec![busy(), busy(), (200, stored.to_owned())]));
    let saved = cloud_hub(hub.port).send_bundle(b"bundle").unwrap();
    assert_eq!(saved.saved, "refs/ignite/tickets/T1.2");
    assert_eq!(hub.seen.lock().unwrap().len(), 3);

    // A busy database every time: nothing was saved, and the session may release again later.
    let hub = FakeHttpHub::start(in_turn(vec![busy()]));
    let failure = cloud_hub(hub.port).send_bundle(b"bundle").unwrap_err();
    assert!(
        matches!(&failure, crate::cloud_hub::BundleFailure::NotSaved(_)),
        "{failure:?}"
    );
    assert_eq!(hub.seen.lock().unwrap().len(), 3);
}

/// A server error or a lost answer may come after the hub pushed the bundle, so it is sent once
/// and its failure is unconfirmed, never a failed save. A refusal saves nothing, and says so.
#[test]
fn a_bundle_whose_answer_is_ambiguous_is_sent_once() {
    use crate::cloud_hub::BundleFailure;
    let hub = FakeHttpHub::start(|_, _, _| (502, r#"{"error": "push timed out"}"#.to_owned()));
    let failure = cloud_hub(hub.port).send_bundle(b"bundle").unwrap_err();
    assert!(
        matches!(&failure, BundleFailure::Unconfirmed(m) if m.contains("push timed out")),
        "{failure:?}"
    );
    assert_eq!(hub.seen.lock().unwrap().len(), 1);

    // The listener reads the request and closes the connection without an answer, as when a
    // proxy or the hub gave up after the push.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(0));
    let counted = requests.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut buffer = [0u8; 4096];
            let _ = std::io::Read::read(&mut stream, &mut buffer);
            *counted.lock().unwrap() += 1;
        }
    });
    let failure = cloud_hub(port).send_bundle(b"bundle").unwrap_err();
    assert!(
        matches!(&failure, BundleFailure::Unconfirmed(_)),
        "{failure:?}"
    );
    assert_eq!(*requests.lock().unwrap(), 1);

    let hub = FakeHttpHub::start(|_, _, _| {
        (
            507,
            r#"{"error": "the session has sent all the saved work it may"}"#.to_owned(),
        )
    });
    let failure = cloud_hub(hub.port).send_bundle(b"bundle").unwrap_err();
    assert!(
        matches!(&failure, BundleFailure::NotSaved(m) if m.contains("land the work")),
        "{failure:?}"
    );
}

#[test]
fn progress_retries_a_failed_write_and_stops_when_the_session_loses_its_ticket() {
    let hub = FakeHttpHub::start(in_turn(vec![
        (507, "storage full".to_owned()),
        (200, "{}".to_owned()),
        busy(),
        (401, "revoked".to_owned()),
        (200, "{}".to_owned()),
    ]));
    let worker = cloud_hub(hub.port);
    worker.report_progress("run").unwrap();
    assert!(worker.report_progress("check").is_err());
    let seen = hub.seen.lock().unwrap();
    assert_eq!(seen.len(), 4);
    for pair in seen.as_chunks::<2>().0 {
        assert_eq!(pair[0].body, pair[1].body);
        for request in pair {
            assert_eq!(request.url, "/cloud/v1/progress");
            assert_eq!(request.authorization.as_deref(), Some("Bearer igcw_00ff"));
        }
    }
}

/// A release sends its cause, so that the hub holds a ticket whose landing a freeze refused
/// until the freeze ends. Until the cause was sent, the hub recorded every cloud release as the
/// worker giving up and offered the finished work to another cloud session during the freeze.
#[test]
fn a_release_keeps_its_cause_across_a_failed_write() {
    use crate::claim::TicketDesk as _;
    use ignite_core::protocol::hub::ReleaseCause;
    let hub = FakeHttpHub::start(in_turn(vec![
        busy(),
        (500, "write failed".to_owned()),
        (200, "{}".to_owned()),
    ]));
    let release = crate::claim::ReleaseRequest {
        ticket: "T1.2".parse().unwrap(),
        machine: "cloud-cse_01AbCdEfGhIjKlMnOpQrStUv".parse().unwrap(),
        session: "cse_01AbCdEfGhIjKlMnOpQrStUv".parse().unwrap(),
        note: "Work saved.".to_owned(),
        needs: None,
        saved: crate::claim::Saved::default(),
        cause: ReleaseCause::LandingFreeze,
        recovery: None,
        hold: Some(ignite_core::protocol::hub::ReleaseHold::Freeze),
        restoration_refused: true,
        incompatible: Some("incompatible calibration for meter".to_owned()),
    };
    cloud_hub(hub.port).release(&release).unwrap();
    let seen = hub.seen.lock().unwrap();
    assert_eq!(seen.len(), 3);
    assert!(
        seen.iter()
            .all(|r| r.body == seen[0].body && r.authorization == seen[0].authorization)
    );
    assert_eq!(seen[0].url, "/cloud/v1/release");
    let sent: ignite_core::protocol::cloud::CloudRelease =
        serde_json::from_str(&seen[0].body).unwrap();
    assert_eq!(sent.cause, ReleaseCause::LandingFreeze, "{}", seen[0].body);
    assert_eq!(
        sent.hold,
        Some(ignite_core::protocol::hub::ReleaseHold::Freeze)
    );
    assert!(sent.restoration_refused);
    assert_eq!(sent.incompatible, release.incompatible);
}

/// A landing's account of a pass that ended without landing goes to the ticket as a comment
/// through the session's comment route, and any other batch is refused, as the cloud's hub
/// takes no other.
#[test]
fn a_one_comment_batch_is_posted_as_a_cloud_comment() {
    use ignite_core::protocol::tickets::{BatchRequest, Operation};
    use ignite_core::traits::Hub as _;
    let hub = FakeHttpHub::start(|_, _, _| (200, r#"{"seq": 7, "results": []}"#.to_owned()));
    let comment = |text: &str| Operation::Comment {
        id: "T1.2".to_owned(),
        text: text.to_owned(),
    };
    let one = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![comment(
            "Landing pass 1 took 60 s and ended without landing: moved.",
        )],
    };
    cloud_hub(hub.port).batch(&one).unwrap();
    let two = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![comment("one"), comment("two")],
    };
    assert!(cloud_hub(hub.port).batch(&two).is_err());

    let seen = hub.seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].url, "/cloud/v1/comments");
    let sent: ignite_core::protocol::cloud::CloudComment =
        serde_json::from_str(&seen[0].body).unwrap();
    assert_eq!(sent.id.as_deref(), Some("T1.2"));
    assert!(sent.text.starts_with("Landing pass 1"), "{}", sent.text);
}

#[test]
fn a_cloud_gate_reads_its_held_checks_with_the_work_token() {
    use ignite_core::traits::Hub as _;
    let answer = r#"{"regressions":[{"check":"pytest:one","ticket":"T1.2","off":true}]}"#;
    let hub = FakeHttpHub::start(in_turn(vec![(200, answer.to_owned())]));
    let cloud = cloud_hub(hub.port);
    let held = cloud.gate_regressions(&"T1.2".parse().unwrap()).unwrap();
    assert_eq!(held[0].check.as_str(), "pytest:one");
    assert!(held[0].off);
    assert!(cloud.gate_regressions(&"T2".parse().unwrap()).is_err());
    let seen = hub.seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].url, "/cloud/v1/regressions/open");
    assert_eq!(seen[0].authorization.as_deref(), Some("Bearer igcw_00ff"));
}

#[test]
fn a_persistent_proxy_failure_refuses_the_cloud_gate_read_after_bounded_retries() {
    use ignite_core::traits::Hub as _;
    let hub = FakeHttpHub::start(|_, _, _| (502, "Bad Gateway".to_owned()));
    let error = cloud_hub(hub.port)
        .gate_regressions(&"T1.2".parse().unwrap())
        .unwrap_err();
    assert!(matches!(error, ignite_core::traits::Error::Unreachable(_)));
    let error = error.to_string();
    assert!(
        error.contains("GET /cloud/v1/regressions/open after "),
        "{error}"
    );
    assert!(
        error.contains(" s and 15 tries answered 502: Bad Gateway"),
        "{error}"
    );
    let seen = hub.seen.lock().unwrap();
    assert_eq!(seen.len(), 15);
    assert!(
        seen.iter()
            .all(|r| r.method == "GET" && r.url == "/cloud/v1/regressions/open")
    );
}

/// A cloud session's landing waits while the hub says another landing has the `staging` lease.
/// An answer that says neither that nor that the lease is granted is no grant: the landing asks
/// again, and only it decides when to go on without the lease.
#[test]
fn an_unusable_answer_about_the_staging_lease_is_an_error_and_never_a_grant() {
    use ignite_core::protocol::tickets::{LeaseBusy, LeaseOp, LeaseReply};
    use ignite_core::traits::Hub as _;
    let busy_now = LeaseBusy {
        holder: Some("m-1:T1".to_owned()),
        expires_at: None,
        position: Some(1),
        seq: None,
        payload: serde_json::json!({"ticket": "T1", "turn": true}),
    };
    let hub = FakeHttpHub::start(in_turn(vec![
        (409, serde_json::to_string(&busy_now).unwrap()),
        (404, "{}".to_owned()),
        (502, "Bad Gateway".to_owned()),
    ]));
    let cloud = cloud_hub(hub.port);
    let ask = || {
        let op = LeaseOp::Acquire {
            holder: "cloud-cse_1:T1.2".to_owned(),
            ttl_s: 180,
            payload: None,
            no_queue: false,
            lost: Some(0),
        };
        cloud.lease("staging", op)
    };
    assert_eq!(ask().unwrap(), LeaseReply::Busy(busy_now));
    for _ in 0..2 {
        ask().unwrap_err();
    }
    assert!(cloud.lands_without_lease());
    // The release queue has a route of its own, so that no other landing waits for it.
    let release = LeaseOp::Release {
        holder: "cloud-cse_1:T1.2".to_owned(),
        if_revision: None,
    };
    let _ = cloud.lease(ignite_core::protocol::leases::RELEASE_QUEUE, release);
    let urls: Vec<_> = hub
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|r| r.url.clone())
        .collect();
    assert_eq!(urls[..3], ["/cloud/v1/staging-lease"; 3]);
    assert_eq!(urls[3], "/cloud/v1/release-queue");
    // A stopped hub gives no answer at all. This asks through a client of its own: `cloud` keeps
    // its connection to the fake hub open, which would hold the request until it timed out.
    let stopped = cloud_hub(crate::hubclient::tests::stopped_hub_port());
    let op = LeaseOp::Acquire {
        holder: "cloud-cse_1:T1.2".to_owned(),
        ttl_s: 180,
        payload: None,
        no_queue: false,
        lost: Some(0),
    };
    stopped.lease("staging", op).unwrap_err();
}

#[test]
fn a_result_lookup_reply_over_ten_mebibytes_is_read_whole() {
    use ignite_core::traits::Hub as _;
    let reply = format!(r#"{{"results":[null]}}{}"#, " ".repeat(11 * 1024 * 1024));
    let hub = FakeHttpHub::start(move |_, _, _| (200, reply.clone()));
    let key = ignite_core::protocol::hub::ResultKey {
        check: "rust:big".parse().unwrap(),
        hash: "0".repeat(64).parse().unwrap(),
        platform: None,
    };
    let results = cloud_hub(hub.port).lookup(&[key]).unwrap();
    assert!(matches!(results.as_slice(), [None]));
}

#[test]
fn large_cloud_result_lookups_go_in_chunks_and_respect_the_budget() {
    use ignite_core::protocol::hub::{LookupReply, LookupRequest, ResultKey};
    use ignite_core::traits::Hub as _;

    let hub = FakeHttpHub::start(|_, _, body| {
        let req: LookupRequest = serde_json::from_str(body).unwrap();
        let reply = LookupReply {
            results: vec![None; req.keys.len()],
        };
        (200, serde_json::to_string(&reply).unwrap())
    });
    let keys: Vec<ResultKey> = (0..2_500)
        .map(|i| ResultKey {
            check: format!("rust:check_{i}").parse().unwrap(),
            hash: "0".repeat(64).parse().unwrap(),
            platform: None,
        })
        .collect();
    let results = cloud_hub(hub.port).lookup(&keys).unwrap();
    assert_eq!(results.len(), keys.len());
    let seen = hub.seen.lock().unwrap().clone();
    assert_eq!(
        seen.len(),
        2,
        "2,500 keys must split across two chunked requests"
    );
    assert!(seen.iter().all(|r| r.url == "/cloud/v1/results/lookup"));

    let mut budgeted = cloud_hub(hub.port);
    budgeted.lookup_budget = std::time::Duration::ZERO;
    let results = budgeted.lookup(&keys).unwrap();
    assert_eq!(results.len(), keys.len());
    assert_eq!(
        hub.seen.lock().unwrap().len(),
        3,
        "with zero budget, only the first chunk is sent and the rest return as misses"
    );
}

#[test]
fn cloud_rechecks_share_discovery_history_until_listing_inputs_change() {
    use crate::checks::GateHistory;
    use crate::checks::sources::CheckHistory as _;
    use crate::cloud_hub::CloudHistory;
    use ignite_core::ids::InputHash;
    use ignite_core::traits::Hub;
    use std::sync::atomic::{AtomicBool, Ordering};

    let fail_required = Arc::new(AtomicBool::new(false));
    let fail_discovery = Arc::new(AtomicBool::new(false));
    let required = Arc::clone(&fail_required);
    let discovery = Arc::clone(&fail_discovery);
    let hub = FakeHttpHub::start(move |_, url, _| {
        if url == "/cloud/v1/emergency" {
            return if required.load(Ordering::SeqCst) {
                (503, "{}".into())
            } else {
                (200, r#"{"emergency":null}"#.into())
            };
        }
        assert!(url.starts_with("/cloud/v1/checks/stats?family="));
        assert!(url.ends_with("&stage_history=1"));
        if discovery.load(Ordering::SeqCst) {
            (503, "{}".into())
        } else {
            (
                200,
                r#"{"failed_30d":["unit:a"],"scores":{"unit:a":1.0}}"#.into(),
            )
        }
    });
    let cloud = Arc::new(cloud_hub(hub.port));
    let history = CloudHistory(Arc::clone(&cloud));
    let landing = GateHistory::default();
    let families = ["unit", "script", "integration", "client"];
    let inputs = InputHash::new("a".repeat(64)).unwrap();
    let changed = InputHash::new("b".repeat(64)).unwrap();
    let read_count = || hub.seen.lock().unwrap().len();

    let before: Vec<_> = (0..3)
        .flat_map(|_| families.map(|family| history.stage_history(family)))
        .collect();
    assert_eq!(read_count(), 12);
    assert!(before.iter().all(Option::is_some));

    let after: Vec<_> = (0..3)
        .flat_map(|_| families.map(|family| landing.stage_history(&history, family, &inputs)))
        .collect();
    assert_eq!(before, after);
    assert_eq!(read_count(), 16, "three passes share four requests");

    fail_discovery.store(true, Ordering::SeqCst);
    assert!(landing.stage_history(&history, "unit", &changed).is_none());
    assert_eq!(read_count(), 17, "changed inputs require a fresh read");
    fail_discovery.store(false, Ordering::SeqCst);
    assert_eq!(landing.stage_history(&history, "unit", &changed), before[0]);
    assert_eq!(read_count(), 18, "a failed optional read is retried");

    assert!(cloud.emergency_in_force().unwrap().is_none());
    fail_required.store(true, Ordering::SeqCst);
    assert!(cloud.emergency_in_force().is_err());
    assert_eq!(read_count(), 20, "required reads go to the hub every time");
}

#[test]
fn cloud_check_history_stops_paginating_when_its_budget_runs_out() {
    use crate::checks::sources::CheckHistory as _;
    use crate::cloud_hub::CloudHistory;

    let hub = FakeHttpHub::start(|_, _, _| {
        let page = serde_json::json!({
            "family": "script",
            "family_rate": 0.0,
            "checks": [{
                "check": "script:a",
                "family": "script",
                "state": "on",
                "areas": [],
                "median_cost": 1.0,
                "unit": "billions"
            }],
            "next_after": "script:a"
        });
        (200, page.to_string())
    });
    let mut cloud = cloud_hub(hub.port);
    cloud.history_budget = std::time::Duration::ZERO;
    let history = CloudHistory(std::sync::Arc::new(cloud));
    let err = history.stats_in("script", &[]).unwrap_err();
    assert!(
        err.to_string().contains("exceeded"),
        "expected budget error, got: {err}"
    );
    assert!(
        hub.seen.lock().unwrap().is_empty(),
        "zero budget stops before sending unbounded pages"
    );
}

#[test]
fn cloud_check_history_stats_by_stops_when_gate_deadline_is_spent() {
    use crate::checks::Deadline;
    use crate::checks::sources::CheckHistory as _;
    use crate::cloud_hub::CloudHistory;
    use ignite_core::fakes::FakeClock;
    use ignite_core::time::Timestamp;

    let hub = FakeHttpHub::start(|_, _, _| {
        let page = serde_json::json!({
            "family": "script",
            "family_rate": 0.0,
            "checks": [],
            "next_after": null
        });
        (200, page.to_string())
    });
    let cloud = cloud_hub(hub.port);
    let history = CloudHistory(std::sync::Arc::new(cloud));
    let clock = FakeClock::new(Timestamp::from_millis(0));
    let deadline = Deadline::after(&clock, std::time::Duration::ZERO);
    let err = history.stats_by("script", &[], deadline).unwrap_err();
    assert!(
        err.to_string().contains("ran out"),
        "expected deadline error, got: {err}"
    );
    assert!(
        hub.seen.lock().unwrap().is_empty(),
        "expired gate deadline stops before sending any request"
    );
}

#[test]
fn cloud_lookup_stops_retrying_once_lookup_budget_is_spent() {
    use ignite_core::traits::Hub as _;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    let hub = FakeHttpHub::start(move |_, _, _| {
        seen.fetch_add(1, Ordering::SeqCst);
        (
            503,
            serde_json::json!({ "error": "busy", "retryable": true }).to_string(),
        )
    });
    let mut cloud = cloud_hub(hub.port);
    cloud.lookup_budget = std::time::Duration::ZERO;
    cloud.retry_pause = std::time::Duration::ZERO;
    let key = ignite_core::protocol::hub::ResultKey {
        check: "unit:a".parse().unwrap(),
        hash: "ab".repeat(32).parse().unwrap(),
        platform: None,
    };
    let err = cloud.lookup(&[key]).unwrap_err();
    assert!(err.to_string().contains("busy"), "got: {err}");
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "exhausted lookup budget must not retry"
    );
}
