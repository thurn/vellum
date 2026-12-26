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

/// Sets the cloud session limit of `claude-b` in the fleet settings.
fn limit_second(conn: &mut Connection, most: u32) {
    let mut settings = hub::fleet_settings::settings(conn).unwrap();
    let version = settings.version;
    let setting = settings.providers.get_mut("claude-b").unwrap();
    setting.cloud_sessions = Some(most);
    hub::fleet_settings::put(conn, version, settings, "operator", start()).unwrap();
}

/// A reservation for a second account is launched and registered as a Claude session. Each
/// account has a session limit of its own, so one that is full does not stop the other.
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

    let full = ask_offering(&mut conn, &["claude-b"], at(4.0));
    let reason = "claude-b is at its cloud cap: 1 of 1";
    assert!(refusal(&full).contains(reason), "{full}");
    let first = ask_offering(&mut conn, &["claude"], at(5.0));
    assert_eq!(first["provider"], "claude", "{first}");
    let full = ask_offering(&mut conn, &["claude"], at(6.0));
    let reason = "claude is at its cloud cap: 1 of 1";
    assert!(refusal(&full).contains(reason), "{full}");
}

/// The fleet settings change a further account's limit, down to none, and leave `claude`'s.
#[test]
fn a_further_accounts_limit_is_set_in_the_fleet_settings() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 1);
    add_account(&mut conn, 1);
    let limits = |conn: &Connection| cloud_status(conn, at(1.0)).unwrap().unwrap().accounts;
    let of = |claude, second| {
        [
            ("claude".to_owned(), Some(claude)),
            ("claude-b".to_owned(), Some(second)),
        ]
        .into()
    };
    assert_eq!(limits(&conn), of(1, 1));
    ticket(&mut conn, "work", &["tier:light"], "engine/src/rules.rs");
    limit_second(&mut conn, 0);
    assert_eq!(limits(&conn), of(1, 0));
    let none = ask_offering(&mut conn, &["claude-b"], at(1.0));
    let reason = "claude-b is limited to 0 cloud sessions";
    assert!(refusal(&none).contains(reason), "{none}");
    limit_second(&mut conn, 5);
    assert_eq!(limits(&conn), of(1, 5));
    let given = ask_offering(&mut conn, &["claude-b"], at(2.0));
    assert_eq!(given["provider"], "claude-b", "{given}");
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
        r#"<dt>Cloud session cap</dt><dd>2<span class="c-muted">0 working, 0 starting</span></dd>"#,
        r#"<dt>Cloud session cap</dt><dd>1<span class="c-muted">0 working, 1 starting</span></dd>"#,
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
    let cap =
        r#"<dt>Cloud session cap</dt><dd>2<span class="c-muted">0 working, 1 starting</span></dd>"#;
    assert!(fleet.contains(cap), "{fleet}");
    assert!(!fleet.contains("· claude"), "{fleet}");
}
