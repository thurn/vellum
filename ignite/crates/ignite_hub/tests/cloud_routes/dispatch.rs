//! Cloud delegation and manual scheduling against both listeners.

use serde_json::{Value, json};

use super::support::*;

#[test]
fn a_delegated_command_goes_from_the_session_to_a_machine_and_its_result_back() {
    use ignite_core::protocol::delegation::{DelegationFile, DelegationResult, decode, encode};
    let hubs = Hubs::start("delegation");
    let id = hubs.create("Cloud work", None);
    let tokens = hubs.session(&id);
    let ask = json!({ "names": ["video"] }).to_string();
    let next = |token: Option<&str>| {
        send(
            hubs.private(),
            "POST",
            "/pj/api/delegations/next",
            token,
            ask.as_bytes(),
        )
    };
    assert_eq!(next(Some(&hubs.machine_token)).json(), Value::Null);

    let request = json!({ "name": "video", "args": ["film", "abc", "1:00"] }).to_string();
    assert_eq!(
        hubs.cloud(
            "POST",
            "/delegations",
            Some(&tokens.report),
            request.as_bytes()
        )
        .status,
        401,
        "the report token may not ask"
    );
    let queued = hubs.cloud(
        "POST",
        "/delegations",
        Some(&tokens.work),
        request.as_bytes(),
    );
    assert_eq!(queued.status, 200, "{}", queued.text());
    let delegation = queued.json()["id"].as_str().unwrap().to_owned();
    let read = format!("/delegations/{delegation}");
    assert_eq!(
        hubs.cloud("GET", &read, Some(&tokens.work), b"").status,
        202
    );

    assert_eq!(next(None).status, 401, "a machine's token is needed");
    let job = next(Some(&hubs.machine_token)).json();
    assert_eq!(job["id"], delegation.as_str());
    assert_eq!(job["args"], json!(["film", "abc", "1:00"]));
    assert_eq!(job["ticket"], id.as_str());

    let result = DelegationResult {
        exit: Some(0),
        stdout: "/arena/abc/film/a.jpg\n".to_owned(),
        files: vec![DelegationFile {
            path: "abc/film/a.jpg".to_owned(),
            printed: "/arena/abc/film/a.jpg".to_owned(),
            bytes: 4,
        }],
        machine: "m-1".to_owned(),
        ..DelegationResult::default()
    };
    let body = encode(&result, &[b"jpeg".to_vec()]);
    let put = format!("/pj/api/delegations/{delegation}");
    let sent = send(
        hubs.private(),
        "PUT",
        &put,
        Some(&hubs.machine_token),
        &body,
    );
    assert_eq!(sent.status, 200, "{}", sent.text());

    let done = hubs.cloud("GET", &format!("{read}?wait=5"), Some(&tokens.work), b"");
    assert_eq!(done.status, 200, "{}", done.text());
    let (got, files) = decode(&done.body).unwrap();
    assert_eq!((got, files), (result, vec![&b"jpeg"[..]]));
    assert_eq!(
        hubs.cloud("GET", &read, Some(&tokens.work), b"").status,
        404,
        "a result is read once"
    );
    // The public way in serves none of the private routes.
    assert_eq!(
        hubs.cloud(
            "POST",
            "/delegations/next",
            Some(&tokens.work),
            ask.as_bytes()
        )
        .status,
        404
    );
}

fn ticket_comments(hubs: &Hubs, ticket: &str) -> Vec<String> {
    let db = hubs.db();
    let mut stmt = db
        .prepare("SELECT text FROM comments WHERE ticket = ?1 ORDER BY n")
        .unwrap();
    stmt.query_map([ticket], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

#[test]
fn a_manual_launch_at_the_cap_waits_names_its_holder_and_comments_when_started() {
    let config = format!(
        "{CONFIG}\n[pool.cloud]\nlauncher = \"m1\"\nenvironment = \"env_test\"\n\
         repository = \"https://example.com/repository\"\nlistener = \"http://127.0.0.1:0\"\n\
         offers = []\nlaunch_tier = \"haiku\"\n"
    );
    let hubs = Hubs::start_with_config("cap-wait", &config);
    let m1_token = ignite_store::hub::tokens::issue(&hubs.db(), &"m1".parse().unwrap()).unwrap();
    let first = hubs.create("Holding the cap", None);
    let queued = hubs.create("Waiting behind the cap", None);

    // Start and claim a session on `first` so the 1-session cap is full.
    let tokens = hubs.session(&first);
    let claimed = hubs.cloud(
        "POST",
        "/claim",
        Some(&tokens.work),
        br#"{"tree":"checkout"}"#,
    );
    assert_eq!(claimed.status, 200, "{}", claimed.text());

    // Launch `queued` manually while at the cap.
    let launch_req = json!({ "ticket": queued }).to_string();
    let launched = send(
        hubs.private(),
        "POST",
        "/pj/api/fleet/cloud/launch",
        Some(&hubs.machine_token),
        launch_req.as_bytes(),
    );
    assert_eq!(launched.status, 200, "{}", launched.text());
    let launched_json = launched.json();
    assert_eq!(launched_json["waiting"]["position"], 1, "{launched_json}");
    assert_eq!(
        launched_json["waiting"]["holding"][0]["session"], SESSION,
        "{launched_json}"
    );

    // The ticket has a comment naming the session holding the cap and the queue position.
    let initial = ticket_comments(&hubs, &queued);
    assert_eq!(initial.len(), 1, "{initial:?}");
    assert!(initial[0].contains(SESSION), "{initial:?}");
    assert!(initial[0].contains("position 1"), "{initial:?}");

    // The fleet view shows `queued` in waiting launches.
    let fleet = send(
        hubs.private(),
        "GET",
        "/pj/api/fleet",
        Some(&hubs.machine_token),
        b"",
    )
    .json();
    assert_eq!(fleet["cloud"]["waiting"][0]["ticket"], queued.as_str());

    // While at the cap, `/next` does not hand out the waiting launch.
    let ask_body = json!({
        "machine": "m1",
        "os": "linux",
        "free_ticket_trees": 1,
        "free_cores": 4.0,
        "families": ["rust"],
        "cloud": true
    })
    .to_string();
    let refused = send(
        hubs.private(),
        "POST",
        "/pj/api/next",
        Some(&m1_token),
        ask_body.as_bytes(),
    );
    assert_eq!(refused.status, 200, "{}", refused.text());
    assert!(refused.json().get("ticket").is_none(), "{}", refused.text());

    // Close `first` so the cap opens up; `/next` now hands out `queued`, and launching it
    // posts a second comment on `queued` saying the session started.
    hubs.batch(&json!([{ "op": "close", "id": first, "reason": "done" }]));
    let next = send(
        hubs.private(),
        "POST",
        "/pj/api/next",
        Some(&m1_token),
        ask_body.as_bytes(),
    );
    assert_eq!(next.status, 200, "{}", next.text());
    let next_json = next.json();
    assert_eq!(next_json["ticket"], queued.as_str(), "{next_json}");
    let code = next_json["code"].as_str().unwrap();

    let start_req = json!({ "ticket": queued, "reservation": code }).to_string();
    let started = send(
        hubs.private(),
        "POST",
        "/pj/api/cloud/launches",
        Some(&m1_token),
        start_req.as_bytes(),
    );
    assert_eq!(started.status, 200, "{}", started.text());

    let after_start = ticket_comments(&hubs, &queued);
    assert_eq!(after_start.len(), 2, "{after_start:?}");
    assert!(after_start[1].contains("started"), "{after_start:?}");
}
