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
    retry_checkout(&mut conn, &code);

    let steps = entries(&conn, &engine, "cloud_checkout_step")
        .into_iter()
        .map(|(entry, _)| entry)
        .collect::<Vec<_>>();
    let step =
        |step: &str, seconds: f64| json!({"thread": RETRY, "step": step, "seconds": seconds});
    assert_eq!(
        steps,
        [
            step("checkout-fetch", 4.0),
            step("checkout-binary", 5.0),
            step("checkout-build", 3000.0),
            step("checkout-fetch", 3.0),
            step("checkout-binary", 1.0),
            step("checkout-daemon", 2.0),
            step("checkout-lease", 4.0),
            step("land-release-build", 350.0),
        ]
    );
    let begins = entries(&conn, &engine, "cloud_checkout_begin");
    assert_eq!(begins.len(), steps.len());
    assert_eq!(
        begins.last(),
        Some(&(
            json!({"thread": RETRY, "step": "land-release-build"}),
            at(3630.0).to_string()
        ))
    );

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
        [(json!(RETRY), at(3620.0).to_string())]
    );
}

/// Exchange one code and retry the checkout, including a repeated claim after a lost reply.
fn retry_checkout(conn: &mut Connection, code: &str) {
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
    let reply = crate::routes::cloud::handle(conn, &exchange, &files, at(600.0));
    assert_eq!(reply.status, 200);

    let tokens: Value = serde_json::from_slice(&reply.body).unwrap();
    let grant = hub::cloud_tokens::verify(conn, tokens["work_token"].as_str().unwrap(), at(600.0))
        .unwrap()
        .unwrap();
    let progress = |conn: &mut Connection, verb: &str, when: f64| {
        let call = crate::routes::cloud::CloudCall {
            route: crate::routes::cloud::route_of("POST", "/cloud/v1/progress").unwrap(),
            path: "/progress",
            query: &[],
            grant: Some(&grant),
            body: &serde_json::to_vec(&json!({"verb": verb})).unwrap(),
        };
        let reply = crate::routes::cloud::handle(conn, &call, &files, at(when));
        assert_eq!(reply.status, 200);
    };
    // The first command finished building but died before it claimed the tree.
    // A heartbeat midway through the build must not shorten its recorded duration.
    progress(conn, "checkout-fetch", 601.0);
    progress(conn, "checkout-binary", 605.0);
    progress(conn, "checkout-build", 610.0);
    for beat in 1..10 {
        progress(conn, "checkout-build", 610.0 + 300.0 * f64::from(beat));
    }
    progress(conn, "checkout-fetch", 3610.0);
    progress(conn, "checkout-binary", 3613.0);
    progress(conn, "checkout-daemon", 3614.0);
    progress(conn, "start", 3616.0);

    let claim = crate::routes::cloud::CloudCall {
        route: crate::routes::cloud::route_of("POST", "/cloud/v1/claim").unwrap(),
        path: "/claim",
        query: &[],
        grant: Some(&grant),
        body: br#"{"tree":"tree-01"}"#,
    };
    for now in [3620.0, 3621.0] {
        let reply = crate::routes::cloud::handle(conn, &claim, &files, at(now));
        assert_eq!(reply.status, 200);
    }

    // Later progress, including a late heartbeat, cannot reopen the checkout.
    progress(conn, "checkout-daemon", 3622.0);
    // A landing build has its own start and finish after the tree was claimed.
    progress(conn, "land-release-build", 3630.0);
    progress(conn, "land-release-build", 3930.0);
    progress(conn, "land-release-build-finished", 3980.0);
    progress(conn, "land", 4000.0);
}

/// Sends a setup report as a container does, with its launch code and no token.
fn report_setup(conn: &mut Connection, body: &Value, now: Timestamp) -> u16 {
    let unused = ignite_core::test_files::temp_dir();
    let attachments = crate::attachments::AttachmentFiles::new(unused.clone(), 1);
    let call = crate::routes::cloud::CloudCall {
        route: crate::routes::cloud::route_of("POST", "/cloud/v1/setup").unwrap(),
        path: "/setup",
        query: &[],
        grant: None,
        body: &serde_json::to_vec(body).unwrap(),
    };
    let files = crate::routes::cloud::CloudFiles {
        attachments: &attachments,
        transcripts: &unused,
        bundles: &unused,
        target: None,
        test_paths: &[],
    };
    crate::routes::cloud::handle(conn, &call, &files, now).status
}

/// A setup that is interrupted and run again reports to the launch it belongs to: the ticket keeps
/// its one claim, and fleet status and history name the step that failed.
#[test]
fn a_repeated_setup_shows_its_failed_step_and_keeps_one_claim() {
    let mut conn = hub_with_cloud();
    add_codex(&mut conn, ignite_core::config::CODEX_CLIENT_VERSION);
    set_cloud_policy(&mut conn, false, 0, 1);
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let body = json!({"ticket": engine, "provider": "codex"});
    let (status, reply) = private_call(&mut conn, "/fleet/cloud/launch", &body, at(1.0));
    assert_eq!(status, 200, "{reply}");
    let reservation = ask_offering(&mut conn, &["codex"], at(2.0));
    let request = json!({"ticket": engine, "reservation": reservation["code"],
                         "provider": "codex", "session": THREAD});
    let (status, minted) = private_call(&mut conn, "/cloud/launches", &request, at(3.0));
    assert_eq!(status, 200, "{minted}");
    let request = json!({"ticket": engine, "session": THREAD, "tier": "default",
                         "routine": "asenvcfg_saved", "started_at": at(4.0)});
    let (status, registered) = private_call(&mut conn, "/cloud/sessions", &request, at(4.0));
    assert_eq!(status, 200, "{registered}");

    let shown = |conn: &Connection, now: f64| {
        let open = crate::routes::dispatch::cloud_status(conn, at(now))
            .unwrap()
            .unwrap()
            .sessions;
        assert_eq!(open.len(), 1);
        // A report is neither the worker's contact nor progress that holds the claim.
        assert!(!open[0].is_working());
        assert_eq!(open[0].last_progress, None);
        open[0].progress_verb.clone()
    };
    assert_eq!(shown(&conn, 5.0), None);
    let steps = [
        (
            "prerequisites",
            "completed",
            None,
            "setup completed prerequisites after 10 s",
        ),
        (
            "build-tools",
            "retrying",
            Some(2),
            "setup retrying build-tools, attempt 2, after 20 s",
        ),
        (
            "build-tools",
            "failed",
            None,
            "setup failed at build-tools after 30 s",
        ),
        // The second run of the setup.
        (
            "prerequisites",
            "completed",
            None,
            "setup completed prerequisites after 40 s",
        ),
        (
            "build-tools",
            "completed",
            None,
            "setup completed build-tools after 50 s",
        ),
    ];
    for (index, (step, state, attempt, label)) in steps.into_iter().enumerate() {
        let seconds = 10.0 * (index as f64 + 1.0);
        let mut body = json!({"code": minted["code"], "step": step, "state": state,
                              "seconds": seconds as u32});
        if let Some(attempt) = attempt {
            body["attempt"] = json!(attempt);
        }
        assert_eq!(report_setup(&mut conn, &body, at(seconds)), 200);
        assert_eq!(shown(&conn, seconds).as_deref(), Some(label));
    }
    let noted: Vec<_> = entries(&conn, &engine, "cloud_setup")
        .into_iter()
        .map(|(new, _)| {
            assert_eq!(new["thread"], THREAD);
            format!("{} {}", new["state"], new["step"]).replace('"', "")
        })
        .collect();
    assert_eq!(
        noted,
        [
            "completed prerequisites",
            "retrying build-tools",
            "failed build-tools",
            "completed build-tools"
        ]
    );
    assert_eq!(entries(&conn, &engine, "machine").len(), 1);

    let mut bad = json!({"code": minted["code"], "step": "a step", "state": "completed",
                         "seconds": 1});
    assert_eq!(report_setup(&mut conn, &bad, at(60.0)), 400);
    bad["code"] = json!("igcc_00");
    assert_eq!(report_setup(&mut conn, &bad, at(60.0)), 401);

    // The reports did not spend the code. Once the worker trades it, setup can report no more.
    let code = minted["code"].as_str().unwrap();
    let traded = ignite_store::hub::cloud_tokens::exchange(&mut conn, code, at(70.0)).unwrap();
    assert!(traded.is_some());
    let late = json!({"code": code, "step": "late", "state": "completed", "seconds": 80});
    assert_eq!(report_setup(&mut conn, &late, at(80.0)), 401);
    assert_eq!(entries(&conn, &engine, "machine").len(), 1);
}
