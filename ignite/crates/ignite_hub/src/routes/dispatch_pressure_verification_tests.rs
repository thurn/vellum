//! A request to verify a staging failure starts on a machine whose build slots are all taken,
//! because a finished cloud landing waits for its short check run.

use super::*;

const NO_SLOT: &str = "waits for a build slot on jarvis: no slot available to tickets";

/// Files a build ticket for each title. Those that start with `Verify` are requests to verify a
/// staging failure, at the allocation the hub gives them.
fn builds(conn: &mut Connection, titles: &[&str]) -> Vec<TicketId> {
    let tickets: Vec<_> = titles
        .iter()
        .map(|title| (*title, &[][..], &[][..]))
        .collect();
    let ids = file(conn, &tickets);
    for (id, title) in ids.iter().zip(titles) {
        classify(conn, id, 1.0, "Edit `app/src/main.rs`");
        if title.starts_with("Verify") {
            conn.execute(
                "UPDATE tickets SET allocation = 1000, metadata =
                     json_set(metadata, '$.baseline_verification', json('{}')) WHERE id = ?1",
                [id.as_str()],
            )
            .unwrap();
        }
    }
    ids
}

/// A machine whose six slots are taken, with a tree ceiling of 100 GB, which is 93.1 GiB.
fn full(free_gb: u64) -> DispatchPressure {
    DispatchPressure {
        build_slots: 6,
        build_slots_free: 0,
        free_gb: Some(free_gb),
        tree_ceiling_gb: Some(100),
        ..DispatchPressure::default()
    }
}

fn waits(reply: &Value) -> bool {
    reply["nothing"]
        .as_str()
        .is_some_and(|reason| reason.contains(NO_SLOT))
}

#[test]
fn one_staging_verification_starts_without_a_free_build_slot() {
    let mut conn = open();
    register(&mut conn);
    let ids = builds(&mut conn, &["build", "Verify a", "Verify b"]);

    // The disk must be larger than one tree may grow, and the daemon must have said how large
    // that is, which an older one that can't give the slot doesn't.
    let unknown = DispatchPressure {
        tree_ceiling_gb: None,
        ..full(900)
    };
    for pressure in [full(93), unknown] {
        let waiting = ask(&mut conn, "local_a", &pressure, 0.0);
        assert!(waits(&waiting), "{waiting}");
    }

    let pressure = full(94);
    let first = ask(&mut conn, "local_a", &pressure, 1.0);
    let started = first["ticket"].as_str().unwrap().to_owned();
    assert!(
        ids[1..].iter().any(|id| id.as_str() == started),
        "an ordinary ticket still waits: {first}"
    );
    let second = ask(&mut conn, "local_b", &pressure, 2.0);
    assert!(waits(&second), "{second}");

    // The same once the first is claimed and its tree holds the extra slot.
    let mut body = claim_reserved(&first, "local_a");
    body["tree"] = json!("tree-07");
    assert_eq!(post(&mut conn, "/claims", &body, at(3.0)).0, 200);
    let mut building = pressure.clone();
    building.slot_holders = [started.parse().unwrap()].into();
    let second = ask(&mut conn, "local_b", &building, 4.0);
    assert!(waits(&second), "{second}");
}

/// The verification doesn't use up a free slot, so the next build ticket can have that one.
#[test]
fn a_staging_verification_leaves_the_last_free_slot_to_another_ticket() {
    let mut conn = open();
    register(&mut conn);
    let ids = builds(&mut conn, &["Verify a", "build", "another build"]);
    let pressure = DispatchPressure {
        build_slots_free: 1,
        ..full(900)
    };
    let mut started = Vec::new();
    for (n, session) in ["local_a", "local_b"].into_iter().enumerate() {
        let reply = ask(&mut conn, session, &pressure, n as f64);
        started.push(reply["ticket"].as_str().unwrap_or_default().to_owned());
    }
    assert_eq!(started[0], ids[0].as_str(), "{started:?}");
    assert!(ids[1..].iter().any(|id| id.as_str() == started[1]));
    let last = ask(&mut conn, "local_c", &pressure, 3.0);
    assert!(waits(&last), "{last}");
}
