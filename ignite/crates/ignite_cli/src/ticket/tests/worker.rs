use serde_json::{Value, json};

use crate::ticket::render::detail;

#[test]
fn ticket_show_prints_the_running_command_and_last_heartbeat() {
    let mut ticket = json!({
        "id": "T1",
        "status": "in_progress",
        "priority": 2,
        "title": "Nightly work",
        "worker": {
            "machine": "cygnus",
            "state": "working",
            "command": "audit A-37916",
            "command_since": "2026-01-01T03:23:00Z",
            "command_running": true,
            "last_running_at": "2026-01-01T04:37:00Z",
        },
    });
    assert!(detail(&ticket).lines().any(|line| line ==
        "worker: cygnus (working) · audit A-37916 since 2026-01-01T03:23:00Z (running) · last seen 2026-01-01T04:37:00Z"));

    ticket["worker"]["command_running"] = json!(false);
    assert!(detail(&ticket).contains("audit A-37916 ended 2026-01-01T03:23:00Z"));

    ticket["worker"] = Value::Null;
    assert!(!detail(&ticket).contains("worker:"));
}
