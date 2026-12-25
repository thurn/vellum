use super::*;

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
