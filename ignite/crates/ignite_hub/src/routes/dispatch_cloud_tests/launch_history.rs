//! What a ticket's history says about each cloud launch of it.

use super::*;

/// The history entries of `ticket` that set `field`, as (new value, time), oldest first.
fn entries(conn: &Connection, ticket: &TicketId, field: &str) -> Vec<(Value, String)> {
    hub::tickets::history(conn, ticket.as_str())
        .unwrap()
        .into_iter()
        .filter_map(|entry| {
            let change = serde_json::to_value(&entry).unwrap();
            let new = change["change"].get(field)?[1].clone();
            (!new.is_null()).then(|| (new, change["at"].as_str().unwrap().to_owned()))
        })
        .collect()
}

#[test]
fn a_retried_launch_keeps_each_attempts_stages_apart() {
    const RETRY: &str = "0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5c";
    let mut conn = hub_with_cloud();
    add_codex(&mut conn, ignite_core::config::CODEX_CLIENT_VERSION);
    set_cloud_policy(&mut conn, false, 0, 1);
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");

    // Assigns the ticket to `thread` at `from` seconds and returns its launch code.
    let launch = |conn: &mut Connection, thread: &str, from: f64| {
        let body = json!({"ticket": engine, "provider": "codex"});
        let (status, reply) = private_call(conn, "/fleet/cloud/launch", &body, at(from));
        assert_eq!(status, 200, "{reply}");
        let reservation = ask_offering(conn, &["codex"], at(from + 1.0));
        let request = json!({"ticket": engine, "reservation": reservation["code"],
                             "provider": "codex", "session": thread});
        let (status, minted) = private_call(conn, "/cloud/launches", &request, at(from + 2.0));
        assert_eq!(status, 200, "{minted}");
        let request = json!({"ticket": engine, "session": thread, "tier": "default",
                             "routine": "asenvcfg_saved", "started_at": at(from + 3.0)});
        let (status, registered) = private_call(conn, "/cloud/sessions", &request, at(from + 3.0));
        assert_eq!(status, 200, "{registered}");
        minted["code"].as_str().unwrap().to_owned()
    };

    launch(&mut conn, THREAD, 1.0);
    let release = json!({"ticket": engine, "session": THREAD, "reason": "the turn ended",
                         "reservation_only": true});
    let (status, reply) = private_call(&mut conn, "/cloud/sessions/release", &release, at(10.0));
    assert_eq!((status, &reply["released"]), (200, &json!(true)), "{reply}");

    let code = launch(&mut conn, RETRY, 20.0);
    // The provider starts the turn long before the worker is heard from.
    let started = json!({"ticket": engine, "session": RETRY, "started_at": at(30.0)});
    for noted in [true, false] {
        let path = "/cloud/sessions/started";
        let (status, reply) = private_call(&mut conn, path, &started, at(31.0));
        assert_eq!((status, &reply["noted"]), (200, &json!(noted)), "{reply}");
    }
    let route = crate::routes::cloud::route_of("POST", "/cloud/v1/exchange").unwrap();
    let attachments =
        crate::attachments::AttachmentFiles::new(ignite_core::test_files::temp_dir(), 1);
    let unused = ignite_core::test_files::temp_dir();
    let exchange = crate::routes::cloud::CloudCall {
        route,
        path: "/exchange",
        query: &[],
        grant: None,
        body: &serde_json::to_vec(&json!({ "code": code })).unwrap(),
    };
    let files = crate::routes::cloud::CloudFiles {
        attachments: &attachments,
        transcripts: &unused,
        bundles: &unused,
        target: None,
        test_paths: &[],
    };
    let reply = crate::routes::cloud::handle(&mut conn, &exchange, &files, at(600.0));
    assert_eq!(reply.status, 200);

    let held: String = conn
        .query_row(
            "SELECT assignee FROM tickets WHERE id = ?1",
            [engine.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    let worker = crate::routes::dispatch::CloudWorker {
        ticket: engine.clone(),
        machine: format!("cloud-{RETRY}").parse().unwrap(),
        session: ignite_core::ids::SessionId::new(&held).unwrap(),
    };
    for now in [900.0, 901.0] {
        let tree = "tree-01".parse().unwrap();
        let reply = crate::routes::dispatch::claim_for_cloud(&mut conn, &worker, tree, at(now));
        assert_eq!(reply.status, 200);
    }

    let assigned = entries(&conn, &engine, "machine");
    assert_eq!(
        assigned.iter().map(|(new, _)| new).collect::<Vec<_>>(),
        [
            &json!(format!("cloud-{THREAD}")),
            &json!(format!("cloud-{RETRY}"))
        ]
    );
    assert_eq!(
        entries(&conn, &engine, "cloud_provider_start"),
        [(
            json!({"thread": RETRY, "at": at(30.0)}),
            at(31.0).to_string()
        )]
    );
    assert_eq!(
        entries(&conn, &engine, "cloud_worker_claim"),
        [(json!(RETRY), at(600.0).to_string())]
    );
    assert_eq!(
        entries(&conn, &engine, "cloud_checkout"),
        [(json!(RETRY), at(900.0).to_string())]
    );
}
