//! Requests share one reading of the tickets while nothing changes, and a dispatch decision still
//! sees every write before it. These tests use a database file, because one in memory shares
//! nothing.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_store::hub;

use crate::routes::dispatch::tests::{at, claim, file, free, post, register, share_providers};

/// What another request does to a ticket between two requests for work.
#[derive(Clone, Copy, Debug)]
enum Change {
    Nothing,
    Claimed,
    Closed,
    /// It gets a dependency on the ticket the first request reserved.
    Blocked,
}

fn ask(conn: &mut Connection, machine: &str, seconds: f64) -> Value {
    let (status, reply) = post(
        conn,
        "/next",
        &free(machine, &[&format!("local_{machine}")]),
        at(seconds),
    );
    assert_eq!(status, 200, "{reply}");
    reply
}

#[test]
fn the_next_request_for_work_sees_a_claim_a_close_and_a_new_dependency() {
    for change in [
        Change::Nothing,
        Change::Claimed,
        Change::Closed,
        Change::Blocked,
    ] {
        let dir = ignite_core::test_files::temp_dir()
            .join(format!("dispatch-shared-{change:?}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hub.db");
        let mut asked = hub::open(&path).unwrap();
        let mut other = hub::open(&path).unwrap();
        share_providers(&mut other, &["claude", "codex"]);
        register(&mut other);
        let ids = file(&mut other, &[("First", &[], &[]), ("Second", &[], &[])]);
        // This request reads the tickets and reserves one of the two, so only one is left.
        let reserved = ask(&mut asked, "m-1", 1.0)["ticket"].clone();
        let left = ids.iter().find(|id| reserved != id.as_str()).unwrap();
        let expected = match change {
            Change::Nothing => json!(left.as_str()),
            Change::Claimed => {
                let body = claim(left.as_str(), "local_c");
                let (status, reply) = post(&mut other, "/claims", &body, at(2.0));
                assert_eq!(status, 200, "{reply}");
                Value::Null
            }
            Change::Closed => {
                other
                    .execute(
                        "UPDATE tickets SET status = 'closed' WHERE id = ?1",
                        [left.as_str()],
                    )
                    .unwrap();
                Value::Null
            }
            Change::Blocked => {
                let blocker = reserved.as_str().unwrap();
                hub::edges::add(
                    &other,
                    left.as_str(),
                    blocker,
                    ignite_core::protocol::tickets::EdgeKind::Blocks,
                )
                .unwrap();
                Value::Null
            }
        };
        let reply = ask(&mut asked, "m-2", 3.0);
        assert_eq!(reply["ticket"], expected, "{change:?}: {reply}");
        drop((asked, other));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
