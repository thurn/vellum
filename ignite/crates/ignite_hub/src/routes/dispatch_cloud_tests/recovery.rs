use super::*;
use crate::routes::dispatch::{CloudWorker, claim_for_cloud, release_for_cloud};

#[test]
fn startup_release_matches_its_launch_revokes_credentials_and_preserves_a_claim() {
    let mut conn = hub_with_cloud();
    add_codex(&mut conn, ignite_core::config::CODEX_CLIENT_VERSION);
    let ticket = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let start_launch = |conn: &mut Connection, thread, offset| {
        let (_, reply) = private_call(
            conn,
            "/fleet/cloud/launch",
            &json!({"ticket": ticket, "provider": "codex"}),
            at(offset),
        );
        assert_eq!(reply["ticket"], ticket.as_str(), "{reply}");
        let reserved = ask_offering(conn, &["codex"], at(offset + 1.0));
        let (status, launch) = private_call(
            conn,
            "/cloud/launches",
            &json!({"ticket": ticket, "provider": "codex", "session": thread,
                   "reservation": reserved["code"]}),
            at(offset + 2.0),
        );
        assert_eq!(status, 200);
        hub::cloud_tokens::exchange(conn, launch["code"].as_str().unwrap(), at(offset + 3.0))
            .unwrap()
            .unwrap()
    };
    let release = |conn: &mut Connection, session, now| {
        let (status, reply) = private_call(
            conn,
            "/cloud/sessions/release",
            &json!({"ticket": ticket, "session": session, "reason": "executor stopped",
                   "reservation_only": true}),
            now,
        );
        assert_eq!(status, 200, "{reply}");
        reply["released"].as_bool().unwrap()
    };

    let old = start_launch(&mut conn, THREAD, 1.0);
    assert!(!release(&mut conn, OTHER_THREAD, at(5.0)));
    assert!(release(&mut conn, THREAD, at(6.0)));
    let next = start_launch(&mut conn, OTHER_THREAD, 7.0);
    assert!(!release(&mut conn, THREAD, at(11.0)));
    // A delayed timeout of the first launch also leaves the next reservation intact.
    let (_, reply) = private_call(
        &mut conn,
        "/cloud/sessions/release",
        &json!({"ticket": ticket, "session": THREAD, "reason": "silent"}),
        at(11.0),
    );
    assert_eq!(reply, json!({"released": false}));
    assert!(
        hub::cloud_tokens::verify(&conn, &old.work_token, at(11.0))
            .unwrap()
            .is_none()
    );

    let worker = CloudWorker {
        ticket: ticket.clone(),
        machine: format!("cloud-{OTHER_THREAD}").parse().unwrap(),
        session: OTHER_THREAD.parse().unwrap(),
    };
    let claimed = claim_for_cloud(&mut conn, &worker, "checkout".parse().unwrap(), at(12.0));
    assert_eq!(claimed.status, 200);
    assert!(!release(&mut conn, OTHER_THREAD, at(13.0)));
    assert!(
        hub::cloud_tokens::verify(&conn, &next.work_token, at(13.0))
            .unwrap()
            .is_some()
    );
    assert_eq!(
        claim_for_cloud(&mut conn, &worker, "checkout".parse().unwrap(), at(14.0)).status,
        200
    );
}

/// Starts the Claude session `session` for the reservation `reserved` of `ticket`: the launcher
/// launches it, and its container trades the launch's code.
fn started(
    conn: &mut Connection,
    ticket: &TicketId,
    session: &str,
    reserved: &Value,
    now: Timestamp,
) {
    let body = json!({"ticket": ticket, "reservation": reserved["code"]});
    let (status, launch) = private_call(conn, "/cloud/launches", &body, now);
    assert_eq!(status, 200, "{launch}");
    let body = json!({"ticket": ticket, "session": session, "tier": "light",
                      "routine": "trig_1", "started_at": now});
    assert_eq!(private_call(conn, "/cloud/sessions", &body, now).0, 200);
    let code = launch["code"].as_str().unwrap();
    let traded = hub::cloud_tokens::exchange(conn, code, now).unwrap();
    assert!(traded.is_some());
}

/// The Claude session `session` takes the next cloud ticket, runs `ignite start` and gives it
/// back because of its container, all at `now`. `incompatible` is the calibration it names.
fn refused_by_its_container(
    conn: &mut Connection,
    ticket: &TicketId,
    session: &str,
    incompatible: Option<&str>,
    now: Timestamp,
) {
    let reserved = ask_offering(conn, &["claude"], now);
    assert_eq!(reserved["ticket"], ticket.as_str(), "{reserved}");
    started(conn, ticket, session, &reserved, now);
    let worker = cloud_worker(ticket, session);
    let claimed = claim_for_cloud(conn, &worker, "checkout".parse().unwrap(), now);
    assert_eq!(claimed.status, 200);
    assert_eq!(give_back(conn, &worker, incompatible, now), 200);
}

fn cloud_worker(ticket: &TicketId, session: &str) -> CloudWorker {
    CloudWorker {
        ticket: ticket.clone(),
        machine: format!("cloud-{session}").parse().unwrap(),
        session: session.parse().unwrap(),
    }
}

fn give_back(
    conn: &mut Connection,
    worker: &CloudWorker,
    incompatible: Option<&str>,
    now: Timestamp,
) -> u16 {
    let release = ignite_core::protocol::cloud::CloudRelease {
        reason: "cloud preflight failed".to_owned(),
        needs: None,
        files: Vec::new(),
        cause: ignite_core::protocol::hub::ReleaseCause::CloudEnvironment,
        hold: None,
        restoration_refused: false,
        incompatible: incompatible.map(str::to_owned),
    };
    release_for_cloud(conn, worker, release, None, now).status
}

const SESSIONS: [&str; 4] = [
    "cse_01AbCdEfGhIjKlMnOpQrStU1",
    "cse_01AbCdEfGhIjKlMnOpQrStU2",
    "cse_01AbCdEfGhIjKlMnOpQrStU3",
    "cse_01AbCdEfGhIjKlMnOpQrStU4",
];
const OLD_TOOL: &str = "incompatible calibration: tool (required 2, observed 1)";
const MINUTE: f64 = 60.0;

/// One ticket went to ten containers in 58 minutes, each made from an image whose installed tool
/// the calibration did not allow, before a provider with another image was given it.
#[test]
fn a_repeated_calibration_refusal_waits_while_other_workers_may_take_the_ticket() {
    let mut conn = hub_with_cloud();
    add_codex(&mut conn, ignite_core::config::CODEX_CLIENT_VERSION);
    set_cloud_policy(&mut conn, true, 2, 1);
    let ticket = ticket(
        &mut conn,
        "engine work",
        &["tier:light"],
        "engine/src/rules.rs",
    );
    refused_by_its_container(&mut conn, &ticket, SESSIONS[0], Some(OLD_TOOL), at(10.0));
    // One refusal does not show that the next container has the same image.
    let last = 60.0;
    refused_by_its_container(&mut conn, &ticket, SESSIONS[1], Some(OLD_TOOL), at(last));

    let waits = ask_offering(&mut conn, &["claude"], at(last + 1.0));
    assert!(waits["ticket"].is_null(), "{waits}");
    let waits = ask_offering(&mut conn, &["claude"], at(last + 30.0 * MINUTE - 1.0));
    assert!(waits["ticket"].is_null(), "{waits}");
    // Another account's image and a fleet machine are not affected. Each gives up its
    // reservation, so that the next one is offered the ticket too.
    let codex = ask_offering(&mut conn, &["codex"], at(last + 2.0));
    assert_eq!(codex["ticket"], ticket.as_str(), "{codex}");
    conn.execute("DELETE FROM reservations", []).unwrap();
    let local = ask(&mut conn, "m-2", false, at(last + 3.0));
    assert_eq!(local["ticket"], ticket.as_str(), "{local}");
    conn.execute("DELETE FROM reservations", []).unwrap();

    // The image is tried again after the wait. The same refusal then waits for longer.
    let third = last + 30.0 * MINUTE;
    refused_by_its_container(&mut conn, &ticket, SESSIONS[2], Some(OLD_TOOL), at(third));
    let waits = ask_offering(&mut conn, &["claude"], at(third + 59.0 * MINUTE));
    assert!(waits["ticket"].is_null(), "{waits}");
    let retried = ask_offering(&mut conn, &["claude"], at(third + 60.0 * MINUTE));
    assert_eq!(retried["ticket"], ticket.as_str(), "{retried}");
}

/// A setup failure names no calibration, and a changed image names another one. Neither shows
/// that the next container would fail the same way.
#[test]
fn transient_failures_and_a_changed_image_are_retried_at_once() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    let ticket = ticket(
        &mut conn,
        "engine work",
        &["tier:light"],
        "engine/src/rules.rs",
    );
    let new_tool = "incompatible calibration: tool (required 2, observed 3)";
    for (index, named) in [None, None, Some(OLD_TOOL), Some(new_tool)]
        .into_iter()
        .enumerate()
    {
        let now = at(10.0 * (index as f64 + 1.0));
        refused_by_its_container(&mut conn, &ticket, SESSIONS[index], named, now);
    }
    let next = ask_offering(&mut conn, &["claude"], at(60.0));
    assert_eq!(next["ticket"], ticket.as_str(), "{next}");
}

/// A container's release that arrives after another session was given the ticket changes neither
/// that claim nor the count of refusals.
#[test]
fn a_late_calibration_refusal_leaves_the_current_claim_alone() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    let ticket = ticket(
        &mut conn,
        "engine work",
        &["tier:light"],
        "engine/src/rules.rs",
    );
    refused_by_its_container(&mut conn, &ticket, SESSIONS[0], Some(OLD_TOOL), at(10.0));
    let stale = cloud_worker(&ticket, SESSIONS[0]);
    let row = |conn: &Connection| hub::tickets::load(conn, ticket.as_str()).unwrap().unwrap();

    let reserved = ask_offering(&mut conn, &["claude"], at(20.0));
    assert_eq!(reserved["ticket"], ticket.as_str(), "{reserved}");
    let before = row(&conn);
    assert_ne!(give_back(&mut conn, &stale, Some(OLD_TOOL), at(21.0)), 200);
    assert_eq!(row(&conn), before);

    started(&mut conn, &ticket, SESSIONS[1], &reserved, at(22.0));
    let before = row(&conn);
    assert_eq!(before.assignee.as_deref(), Some(SESSIONS[1]));
    assert_ne!(give_back(&mut conn, &stale, Some(OLD_TOOL), at(23.0)), 200);
    assert_eq!(row(&conn), before);
    let worker = cloud_worker(&ticket, SESSIONS[1]);
    let claimed = claim_for_cloud(&mut conn, &worker, "checkout".parse().unwrap(), at(24.0));
    assert_eq!(claimed.status, 200);
}
