use super::*;
use crate::routes::dispatch::{CloudWorker, cloud_status};

/// Gives the cloud a second Claude account, `claude-b`, with `share` in the mix.
fn add_account(conn: &mut Connection, share: u32) {
    let mut routing = Routing::load(conn).unwrap();
    let account = ignite_core::config::CloudAccount {
        environment: "env_b".to_owned(),
        max_sessions: None,
    };
    let cloud = routing.cloud.as_mut().unwrap();
    cloud.accounts.insert("claude-b".to_owned(), account);
    routing.publish(conn).unwrap();
    let mut settings = hub::fleet_settings::settings(conn).unwrap();
    let version = settings.version;
    settings
        .providers
        .entry("claude-b".to_owned())
        .or_default()
        .share = share;
    hub::fleet_settings::put(conn, version, settings, "operator", start()).unwrap();
}

/// Launches a Claude session for the reservation `given`, as its account's launcher does.
fn launched(conn: &mut Connection, given: &Value) {
    let launch = json!({"ticket": given["ticket"], "reservation": given["code"]});
    let (status, reply) = private_call(conn, "/cloud/launches", &launch, at(2.0));
    assert_eq!(status, 200, "{reply}");
    let session = json!({"ticket": given["ticket"], "session": "cse_01AbCdEfGhIjKlMnOpQrStUv",
                         "tier": "light", "routine": "trig_1", "started_at": at(3.0)});
    let (status, reply) = private_call(conn, "/cloud/sessions", &session, at(3.0));
    assert_eq!((status, &reply["accepted"]), (200, &json!(true)), "{reply}");
}

/// A reservation for a second account is launched and registered as a Claude session, and
/// counts against the same session cap.
#[test]
fn a_second_accounts_launcher_is_given_minted_and_registered_a_ticket() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 1);
    let labels = ["tier:light"];
    ticket(&mut conn, "engine work", &labels, "engine/src/rules.rs");
    ticket(&mut conn, "more work", &labels, "engine/src/rules.rs");
    let unknown = ask_offering(&mut conn, &["claude-b"], start());
    assert!(unknown["ticket"].is_null(), "not configured yet: {unknown}");

    add_account(&mut conn, 1);
    let given = ask_offering(&mut conn, &["claude-b"], at(1.0));
    assert_eq!(given["provider"], "claude-b");
    launched(&mut conn, &given);

    let capped = ask_offering(&mut conn, &["claude"], at(4.0));
    assert!(refusal(&capped).contains("at its cap: 1 of 1"), "{capped}");
}

/// Each account's launcher asks for itself, so a pin or a zero share keeps a ticket to one.
#[test]
fn a_pin_routes_a_ticket_to_one_account() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    add_account(&mut conn, 0);
    let plain = ticket(&mut conn, "plain", &["tier:light"], "engine/src/rules.rs");
    let labels = ["tier:light", "provider:claude-b"];
    let pinned = ticket(&mut conn, "pinned", &labels, "engine/src/rules.rs");
    let second = ask_offering(&mut conn, &["claude-b"], at(1.0));
    assert_eq!(second["ticket"], pinned.as_str(), "{second}");
    launched(&mut conn, &second);
    let first = ask_offering(&mut conn, &["claude"], at(4.0));
    assert_eq!(first["ticket"], plain.as_str(), "{first}");
}

/// The dashboard page at `path`, as the private listener shows it.
fn dashboard(conn: &Connection, path: &str) -> String {
    let request = super::super::super::Request {
        method: "GET".to_owned(),
        path: path.to_owned(),
        query: Vec::new(),
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let site = crate::dashboard::serve::Site {
        project: "proj",
        private: true,
        ..Default::default()
    };
    let response = crate::dashboard::serve::serve_with(conn, &request, &site, at(5.0)).unwrap();
    assert_eq!(response.status, 200, "{path}");
    String::from_utf8(response.body).unwrap()
}

/// A cloud session's account is reported while its reservation and its claim are open, and the
/// ticket page still names it once the ticket is closed.
#[test]
fn a_cloud_sessions_account_is_shown_while_it_works_and_after_it_closes() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    add_account(&mut conn, 1);
    let filed = ticket(&mut conn, "work", &["tier:light"], "engine/src/rules.rs");
    let given = ask_offering(&mut conn, &["claude-b"], at(1.0));
    launched(&mut conn, &given);
    let status = cloud_status(&conn, at(4.0)).unwrap().unwrap();
    assert_eq!(status.account_counts("claude-b"), (0, 1), "{status:?}");
    assert_eq!(status.account_counts("claude"), (0, 0), "{status:?}");
    let row = "<dt>Account</dt><dd>claude-b</dd>";
    let path = format!("/{filed}");
    let page = dashboard(&conn, &path);
    assert!(page.contains(row), "{page}");
    let fleet = dashboard(&conn, "/fleet");
    for shown in [
        "<dt>Open in claude</dt><dd>0 working, 0 starting</dd>",
        "<dt>Open in claude-b</dt><dd>0 working, 1 starting</dd>",
        " · claude-b</span>",
    ] {
        assert!(fleet.contains(shown), "{shown}: {fleet}");
    }

    let session = "cse_01AbCdEfGhIjKlMnOpQrStUv";
    let worker = CloudWorker {
        ticket: filed.clone(),
        machine: format!("cloud-{session}").parse().unwrap(),
        session: session.parse().unwrap(),
    };
    let reply = crate::routes::dispatch::close_for_cloud(
        &mut conn,
        &worker,
        &filed,
        "done".to_owned(),
        None,
        at(4.0),
    );
    assert_eq!(reply.status, 200);
    let page = dashboard(&conn, &path);
    assert!(page.contains(row), "{page}");
}

/// With one Claude account the Cloud section names none.
#[test]
fn the_cloud_section_names_no_account_when_there_is_one() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    ticket(&mut conn, "work", &["tier:light"], "engine/src/rules.rs");
    let given = ask_offering(&mut conn, &["claude"], at(1.0));
    launched(&mut conn, &given);
    let fleet = dashboard(&conn, "/fleet");
    assert!(fleet.contains("0 working, 1 starting, limit 2"), "{fleet}");
    assert!(!fleet.contains("Open in "), "{fleet}");
    assert!(!fleet.contains("· claude"), "{fleet}");
}
