use ignite_core::protocol::cloud::{CLOUD_ROUTES, TokenScope};
use ignite_core::protocol::emergency::{Emergency, EmergencyScope};
use ignite_core::protocol::leases::RELEASE_QUEUE;
use ignite_core::protocol::tickets::{LeaseOp, LeaseReply};
use ignite_store::hub::{emergency, leases};
use serde_json::json;

use super::support::*;

#[test]
fn a_work_token_reads_the_emergency_in_force() {
    let hubs = Hubs::start("emergency");
    let ticket = hubs.create("Cloud work", None);
    let tokens = hubs.session(&ticket);
    let work = Some(tokens.work.as_str());

    let reply = hubs.cloud("GET", "/emergency", work, b"");
    assert_eq!(reply.status, 200, "{}", reply.text());
    assert_eq!(reply.json(), json!({ "emergency": null }));

    let declared_at = now();
    let freeze = Emergency {
        ticket: hubs.create("Landing freeze", None).parse().unwrap(),
        session: "local_incident".parse().unwrap(),
        machine: "m-1".parse().unwrap(),
        declared_at,
        renewed_at: declared_at,
        scope: EmergencyScope::Landings,
        allowed: Vec::new(),
        until_master_holds: None,
    };
    emergency::impose(&hubs.db(), &freeze).unwrap();

    let reply = hubs.cloud("GET", "/emergency", work, b"");
    assert_eq!(reply.status, 200, "{}", reply.text());
    assert_eq!(reply.json(), json!({ "emergency": freeze }));

    for token in [None, Some(tokens.report.as_str())] {
        let reply = hubs.cloud("GET", "/emergency", token, b"");
        assert_eq!(reply.status, 401, "{}", reply.text());
        assert_eq!(reply.json(), json!({}));
    }
}

#[test]
fn every_registered_route_reaches_a_handler_through_the_cloud_listener() {
    let hubs = Hubs::start("registry");
    let ticket = hubs.create("Cloud work", None);
    let tokens = hubs.session(&ticket);

    for route in CLOUD_ROUTES {
        let path = route
            .path
            .replace("{id}", &ticket)
            .replace("{name}", "absent.png");
        let token = match route.scope {
            Some(TokenScope::Work) => Some(tokens.work.as_str()),
            Some(TokenScope::Report) => Some(tokens.report.as_str()),
            None => None,
        };
        // An empty body reaches each handler without a claim, landing or release. The
        // maintenance routes refuse a ticket that is not a maintenance round with a 403, and an
        // upload of nothing is no known kind of file (415).
        let reply = hubs.cloud(route.method, &path, token, b"");
        assert!(
            matches!(reply.status, 200 | 400 | 403 | 404 | 415)
                && reply.json()["error"] != "Unknown route",
            "{} {path}: {} {}",
            route.method,
            reply.status,
            reply.text()
        );
    }
}

/// An attached long verb in a cloud session reports progress with its work token. The hub
/// stamps it with its own clock on that token, which the cloud launcher reads to tell a busy
/// session from a silent one.
#[test]
fn a_work_token_reports_progress_on_itself_stamped_by_the_hub() {
    let hubs = Hubs::start("progress");
    let ticket = hubs.create("Cloud work", None);
    let tokens = hubs.session(&ticket);
    let work = Some(tokens.work.as_str());
    let stored = || -> (Option<String>, Option<String>) {
        hubs.db()
            .query_row(
                "SELECT progress_at, progress_verb FROM cloud_tokens
                  WHERE ticket = ?1 AND scope = 'work'",
                [&ticket],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
    };
    assert_eq!(stored(), (None, None));

    let before = now();
    let reply = hubs.cloud("POST", "/progress", work, br#"{"verb":"land"}"#);
    assert_eq!(reply.status, 200, "{}", reply.text());
    let (at, verb) = stored();
    let at = at.unwrap();
    assert!(at >= before.to_string(), "{at} before {before}");
    assert_eq!(verb.as_deref(), Some("land"));

    // A malformed verb, and a report token, change nothing.
    let bad = hubs.cloud("POST", "/progress", work, br#"{"verb":"land; rm"}"#);
    assert_eq!(bad.status, 400, "{}", bad.text());
    let report = Some(tokens.report.as_str());
    let refused = hubs.cloud("POST", "/progress", report, br#"{"verb":"check"}"#);
    assert_eq!(refused.status, 401, "{}", refused.text());
    assert_eq!(stored(), (Some(at), Some("land".to_owned())));
}

/// `ignite pool stop` on a cloud session's ticket revokes the session's work token. A cloud
/// session sends no heartbeat, so the stop order alone never reached it, and during an incident
/// a stopped cloud session landed about 35 minutes after it was stopped.
#[test]
fn a_stop_revokes_a_cloud_sessions_work_token() {
    // The cloud status is empty unless the hub is configured with a cloud pool.
    let config = format!(
        "{CONFIG}\n[pool.cloud]\nlauncher = \"m1\"\nenvironment = \"env_test\"\n\
         repository = \"https://example.com/repository\"\nlistener = \"http://127.0.0.1:0\"\n\
         offers = []\nlaunch_tier = \"haiku\"\n"
    );
    let hubs = Hubs::start_with_config("stop", &config);
    let ticket = hubs.create("Cloud work", None);
    let tokens = hubs.session(&ticket);
    let work = Some(tokens.work.as_str());
    let claimed = hubs.cloud("POST", "/claim", work, br#"{"tree":"checkout"}"#);
    assert_eq!(claimed.status, 200, "{}", claimed.text());
    let session: String = hubs
        .db()
        .query_row(
            "SELECT session FROM tickets WHERE id = ?1",
            [&ticket],
            |row| row.get(0),
        )
        .unwrap();

    let checkout = hubs.dir.join("checkout");
    git(
        &checkout,
        &["commit", "--quiet", "--allow-empty", "-m", "work"],
    );
    git(
        &checkout,
        &[
            "bundle",
            "create",
            "--quiet",
            "../w.bundle",
            "origin/main..HEAD",
        ],
    );
    let bundle = std::fs::read(hubs.dir.join("w.bundle")).unwrap();
    let stored = hubs.cloud("PUT", "/bundle", work, &bundle);
    assert_eq!(stored.status, 200, "{}", stored.text());
    let saved = stored.json()["saved"].as_str().unwrap().to_owned();
    assert_eq!(cloud_sessions(&hubs), 1);

    let order = json!({"ticket": ticket, "session": session, "reason": "it looped", "by": "ic"});
    let stopped = send(
        hubs.private(),
        "POST",
        "/pj/api/stop",
        Some(&hubs.machine_token),
        order.to_string().as_bytes(),
    );
    assert_eq!(stopped.status, 200, "{}", stopped.text());

    let reply = hubs.cloud("GET", "/emergency", work, b"");
    assert_eq!(reply.status, 401, "{}", reply.text());

    let held: (String, Option<String>, Option<String>, Option<String>) = hubs
        .db()
        .query_row(
            "SELECT status, session, machine, tree FROM tickets WHERE id = ?1",
            [&ticket],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(held, ("open".to_owned(), None, None, None));
    let comment: String = hubs
        .db()
        .query_row(
            "SELECT text FROM comments WHERE ticket = ?1 AND text LIKE 'Released:%'",
            [&ticket],
            |row| row.get(0),
        )
        .unwrap();
    assert!(comment.contains("it looped"), "{comment}");
    assert!(comment.contains(&saved), "{comment}");
    assert_eq!(cloud_sessions(&hubs), 0);
}

/// How many sessions the cloud status counts.
fn cloud_sessions(hubs: &Hubs) -> usize {
    ignite_hub::routes::dispatch::cloud_status(&hubs.db(), now())
        .unwrap()
        .map_or(0, |status| status.sessions.len())
}

/// A cloud session's landing takes the `staging` lease for its own ticket only, waits while a
/// fleet landing has it, and cannot pass for a tip round, which would go first.
#[test]
fn a_work_token_takes_the_staging_lease_for_its_own_landing() {
    let hubs = Hubs::start("staging-lease");
    let ticket = hubs.create("Cloud work", None);
    let tokens = hubs.session(&ticket);
    let work = Some(tokens.work.as_str());
    let holder = format!("cloud-{SESSION}:{ticket}");
    let ask = |holder: &str| {
        json!({
            "op": "acquire", "holder": holder, "ttl_s": 9000, "lost": 1,
            "payload": {"ticket": "T9", "class": "tip", "turn": true},
        })
        .to_string()
    };
    let fleet = LeaseOp::Acquire {
        holder: "m-1:T1".to_owned(),
        ttl_s: 180,
        payload: Some(json!({"ticket": "T1", "turn": true})),
        no_queue: false,
        lost: Some(2),
    };
    let mut db = hubs.db();
    leases::apply(&mut db, "staging", &fleet, "m-1", now()).unwrap();

    let other = hubs.cloud("POST", "/staging-lease", work, ask("m-1:T1").as_bytes());
    assert_eq!(other.status, 403, "{}", other.text());
    let busy = hubs.cloud("POST", "/staging-lease", work, ask(&holder).as_bytes());
    assert_eq!(busy.status, 409, "{}", busy.text());
    assert_eq!(busy.json()["holder"], "m-1:T1");
    assert_eq!(busy.json()["position"], 1);
    assert_eq!(busy.json()["payload"]["lost"], 2);

    let release = LeaseOp::Release {
        holder: "m-1:T1".to_owned(),
        if_revision: None,
    };
    leases::apply(&mut db, "staging", &release, "m-1", now()).unwrap();
    let held = hubs.cloud("POST", "/staging-lease", work, ask(&holder).as_bytes());
    assert_eq!(held.status, 200, "{}", held.text());
    let payload = &held.json()["payload"];
    assert_eq!(payload["ticket"], ticket.as_str());
    assert_eq!(payload["class"], serde_json::Value::Null);
    let lease = &leases::list(&db, now()).unwrap()[0];
    assert!(lease.expires_at.seconds_since(now()) <= 180.0);
}

/// A cloud landing that changes Ignite waits in a queue that fleet landings share, and holding it
/// leaves the `staging` lease free for every other landing.
#[test]
fn a_work_token_takes_its_turn_in_the_release_queue_apart_from_the_staging_lease() {
    let hubs = Hubs::start("release-queue");
    let ticket = hubs.create("Change Ignite", None);
    let tokens = hubs.session(&ticket);
    let work = Some(tokens.work.as_str());
    let holder = format!("cloud-{SESSION}:{ticket}");
    let ask = |holder: &str| {
        json!({"op": "acquire", "holder": holder, "ttl_s": 180, "lost": 0,
               "payload": {"ticket": ticket}})
        .to_string()
    };
    let fleet = |holder: &str| LeaseOp::Acquire {
        holder: holder.to_owned(),
        ttl_s: 180,
        payload: Some(json!({"ticket": "T1"})),
        no_queue: false,
        lost: Some(0),
    };
    let mut db = hubs.db();
    leases::apply(&mut db, RELEASE_QUEUE, &fleet("m-1:T1"), "m-1", now()).unwrap();

    let other = hubs.cloud("POST", "/release-queue", work, ask("m-1:T1").as_bytes());
    assert_eq!(other.status, 403, "{}", other.text());
    let busy = hubs.cloud("POST", "/release-queue", work, ask(&holder).as_bytes());
    assert_eq!(busy.status, 409, "{}", busy.text());
    assert_eq!(busy.json()["payload"]["ticket"], "T1");

    let release = LeaseOp::Release {
        holder: "m-1:T1".to_owned(),
        if_revision: None,
    };
    leases::apply(&mut db, RELEASE_QUEUE, &release, "m-1", now()).unwrap();
    // The cloud landing asked first, so a landing that asks now waits behind it.
    let later = leases::apply(&mut db, RELEASE_QUEUE, &fleet("m-1:T2"), "m-1", now()).unwrap();
    assert!(matches!(later, LeaseReply::Busy(busy) if busy.position == Some(2)));
    let held = hubs.cloud("POST", "/release-queue", work, ask(&holder).as_bytes());
    assert_eq!(held.status, 200, "{}", held.text());
    let card = leases::apply(&mut db, "staging", &fleet("m-1:T3"), "m-1", now()).unwrap();
    assert!(matches!(card, LeaseReply::Held(_)));
}
