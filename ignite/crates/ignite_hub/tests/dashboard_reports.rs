//! Filing bug reports from the Ignite status dashboard: the private listener enables the page
//! hooks for a Tailscale user and accepts `POST /api/reports` with screenshots and diagnostics,
//! while the public listener shows no hooks and refuses writes.
#![allow(clippy::format_collect)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use serde_json::{Value, json};

use ignite_core::config::Config;
use ignite_hub::server::HubServer;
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

/// A valid 1×1 transparent PNG, base64-encoded.
const TINY_PNG_B64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

const BROWSER: &[(&str, &str)] = &[
    ("Tailscale-User-Login", "someone@example.com"),
    ("X-Ignite-Dashboard", "1"),
];

fn send(
    address: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> (u16, String) {
    let extra: String = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect();
    let message = format!(
        "{method} {path} HTTP/1.0\r\nHost: hub\r\nConnection: close\r\n{extra}\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(message.as_bytes()).unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    let status = reply.split(' ').nth(1).unwrap().parse().unwrap();
    let body = reply
        .split_once("\r\n\r\n")
        .map_or("", |(_, body)| body)
        .to_owned();
    (status, body)
}

fn start_servers(
    name: &str,
) -> (
    std::path::PathBuf,
    ignite_hub::server::RunningHub,
    ignite_hub::server::RunningHub,
) {
    let dir = ignite_core::test_files::temp_dir().join(format!(
        "ignite-dashboard-reports-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let database = dir.join("hub.sqlite");
    {
        let conn = hub::open(&database).unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
            rusqlite::params![ignite_store::hub::meta::HUB_VERSION, "deadbeef1234"],
        )
        .unwrap();
    }
    let server = HubServer {
        config: Config::parse("ignite.toml", CONFIG).unwrap(),
        listen: "127.0.0.1:0".to_owned(),
        database,
        wordmark: None,
    };
    let private = server.start().unwrap();
    let public = server.start_read_only().unwrap();
    (dir, private, public)
}

#[test]
fn page_hooks_show_only_for_tailscale_users_on_private_listener() {
    let (dir, private, public) = start_servers("hooks");

    let (status, auth_home) = send(
        private.address(),
        "GET",
        "/",
        &[("Tailscale-User-Login", "someone@example.com")],
        "",
    );
    assert_eq!(status, 200);
    assert!(auth_home.contains(r#"<meta name="cirrus-bug-report" content="1">"#));
    assert!(auth_home.contains("data-bug-report"));

    let (status, auth_checks) = send(
        private.address(),
        "GET",
        "/checks",
        &[("Tailscale-User-Login", "someone@example.com")],
        "",
    );
    assert_eq!(status, 200);
    assert!(auth_checks.contains(r#"<meta name="cirrus-bug-report" content="1">"#));

    let (status, anon_home) = send(private.address(), "GET", "/", &[], "");
    assert_eq!(status, 200);
    assert!(!anon_home.contains("cirrus-bug-report"));
    assert!(!anon_home.contains("data-bug-report"));

    let (status, public_home) = send(public.address(), "GET", "/", BROWSER, "");
    assert_eq!(status, 200);
    assert!(!public_home.contains("cirrus-bug-report"));
    assert!(!public_home.contains("data-bug-report"));

    public.stop();
    private.stop();
    let _ = std::fs::remove_dir_all(dir);
}

fn sample_payload() -> String {
    json!({
        "description": "Fleet table overflows on narrow screens\nThe right column is clipped.",
        "url": "/fleet?tab=machines",
        "page_title": "Fleet — Ignite",
        "platform": "macOS · Chrome",
        "user_agent": "Mozilla/5.0",
        "viewport": { "width": 375, "height": 720, "dpr": 2.0 },
        "scroll": { "x": 0, "y": 120 },
        "theme": "dark",
        "selection": { "x": 16, "y": 80, "width": 300, "height": 140, "whole": false },
        "request_key": "dashboard-report:test-key-1",
        "diagnostics": { "capture_method": "svg", "errors": [] },
        "window_png": format!("data:image/png;base64,{TINY_PNG_B64}"),
        "screenshot_png": format!("data:image/png;base64,{TINY_PNG_B64}"),
    })
    .to_string()
}

fn assert_rejections(private: SocketAddr, public: SocketAddr, valid_payload: &str) {
    assert_eq!(
        send(public, "POST", "/api/reports", BROWSER, valid_payload).0,
        405
    );
    assert_eq!(
        send(
            private,
            "POST",
            "/api/reports",
            &[("Tailscale-User-Login", "someone@example.com")],
            valid_payload
        )
        .0,
        401
    );
    assert_eq!(
        send(
            private,
            "POST",
            "/api/reports",
            &[("X-Ignite-Dashboard", "1")],
            valid_payload
        )
        .0,
        401
    );
    assert_eq!(
        send(
            private,
            "POST",
            "/api/reports",
            BROWSER,
            &json!({"description": "   "}).to_string()
        )
        .0,
        400
    );
    assert_eq!(
        send(
            private,
            "POST",
            "/api/reports",
            BROWSER,
            &json!({"description": "Bad png", "screenshot_png": "bm90LWEtcG5n"}).to_string()
        )
        .0,
        415
    );
}

#[test]
fn post_reports_creates_pending_bug_ticket_with_attachments() {
    let (dir, private, public) = start_servers("post");
    let valid_payload = sample_payload();
    assert_rejections(private.address(), public.address(), &valid_payload);

    let (status, body) = send(
        private.address(),
        "POST",
        "/api/reports",
        BROWSER,
        &valid_payload,
    );
    assert_eq!(status, 200, "{body}");
    let reply: Value = serde_json::from_str(&body).unwrap();
    let id = reply["id"].as_str().unwrap().to_owned();
    assert!(id.starts_with('B'), "expected B-prefixed id, got {id}");
    assert_eq!(reply["url"], format!("/{id}"));
    assert_eq!(
        reply["attachments"],
        json!(["screenshot.png", "window.png", "report.json"])
    );

    // Retrying with the same request_key is idempotent.
    let (status, retry_body) = send(
        private.address(),
        "POST",
        "/api/reports",
        BROWSER,
        &valid_payload,
    );
    assert_eq!(status, 200, "{retry_body}");
    assert_eq!(
        serde_json::from_str::<Value>(&retry_body).unwrap()["id"],
        id
    );

    verify_filed_report(private.address(), &id);

    public.stop();
    private.stop();
    let _ = std::fs::remove_dir_all(dir);
}

fn verify_filed_report(address: SocketAddr, id: &str) {
    let (status, ticket_json) = send(address, "GET", &format!("/pj/api/tickets/{id}"), &[], "");
    assert_eq!(status, 200, "{ticket_json}");
    let detail: Value = serde_json::from_str(&ticket_json).unwrap();
    assert_eq!(detail["status"], "pending_approval");
    assert_eq!(detail["type"], "bug");
    assert_eq!(detail["title"], "Fleet table overflows on narrow screens");
    let labels: Vec<&str> = detail["labels"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(labels.contains(&"bug-report") && labels.contains(&"bug-report:dashboard"));
    assert!(!labels.contains(&"bug-report:public"));
    assert_eq!(detail["metadata"]["bug_report"]["commit"], "deadbeef1234");
    assert_eq!(
        detail["metadata"]["bug_report"]["platform"],
        "macOS · Chrome"
    );
    assert_eq!(detail["metadata"]["bug_report"]["source"], "dashboard");

    let (status, report_json) = send(
        address,
        "GET",
        &format!("/pj/api/tickets/{id}/attachments/report.json"),
        &[],
        "",
    );
    assert_eq!(status, 200, "{report_json}");
    let report: Value = serde_json::from_str(&report_json).unwrap();
    assert_eq!(report["url"], "/fleet?tab=machines");
    assert_eq!(report["theme"], "dark");
    assert_eq!(report["diagnostics"]["capture_method"], "svg");

    let (status, reports_page) = send(
        address,
        "GET",
        "/reports",
        &[("Tailscale-User-Login", "someone@example.com")],
        "",
    );
    assert_eq!(status, 200);
    let inbox =
        &reports_page[reports_page.find("Inbox").unwrap()..reports_page.find("Triaged").unwrap()];
    assert!(inbox.contains(id) && inbox.contains("Owner") && inbox.contains("Dashboard"));
    assert!(inbox.contains("deadbeef1234") && inbox.contains("macOS · Chrome"));
    assert!(inbox.contains("The right column is clipped."));
    assert!(inbox.contains("Screenshot") && inbox.contains("Window"));
}
