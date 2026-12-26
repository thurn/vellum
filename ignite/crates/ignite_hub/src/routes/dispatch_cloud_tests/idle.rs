//! The home page warns when a cloud provider may keep more sessions open than there are tickets
//! it can take, as it does for an idle fleet machine.

use super::*;

use ignite_store::hub::fleet::FleetPause;

const SILENT_S: f64 = 600.0;

/// Each idle provider with its open sessions and its limit.
fn idle(conn: &Connection, now: Timestamp) -> Vec<(String, u32, u32)> {
    crate::routes::dispatch::idle_cloud(conn, now, SILENT_S)
        .unwrap()
        .into_iter()
        .map(|cloud| (cloud.provider, cloud.open, cloud.limit))
        .collect()
}

fn of(provider: &str, open: u32, limit: u32) -> (String, u32, u32) {
    (provider.to_owned(), open, limit)
}

fn set_claude(conn: &mut Connection, enabled: bool) {
    let mut settings = hub::fleet_settings::settings(conn).unwrap();
    let version = settings.version;
    let setting = settings.providers.entry("claude".to_owned()).or_default();
    setting.enabled = enabled;
    setting.share = 1;
    hub::fleet_settings::put(conn, version, settings, "operator", start()).unwrap();
}

fn home(conn: &Connection, now: Timestamp) -> String {
    let request = super::super::Request {
        method: "GET".into(),
        path: "/".into(),
        query: Vec::new(),
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let response = crate::dashboard::serve::serve(conn, &request, "proj", now).unwrap();
    assert_eq!(response.status, 200);
    String::from_utf8(response.body).unwrap()
}

#[test]
fn free_cloud_sessions_with_no_ticket_to_take_are_named_on_the_home_page() {
    let mut conn = hub_with_cloud();
    add_codex(&mut conn, ignite_core::config::CODEX_CLIENT_VERSION);
    set_claude(&mut conn, true);
    set_cloud_policy(&mut conn, true, 2, 1);

    let page = home(&conn, at(1.0));
    assert!(
        page.contains(
            "Cloud capacity is idle: claude (0 of 2 sessions open) and codex (0 of 1 sessions \
             open) can take more tickets, but no eligible tickets are available"
        ),
        "{page}"
    );

    // One session is open and nothing else waits, so each provider has a place left.
    ticket(&mut conn, "work", &[], "engine/src/rules.rs");
    let reply = ask_offering(&mut conn, &["claude"], at(2.0));
    assert!(reply["ticket"].is_string(), "{reply}");
    assert_eq!(
        idle(&conn, at(3.0)),
        [of("claude", 1, 2), of("codex", 0, 1)]
    );

    // One waiting ticket fills only one of the two places, and a second fills the other.
    ticket(&mut conn, "more", &[], "engine/src/rules.rs");
    assert_eq!(idle(&conn, at(3.0)), [of("codex", 0, 1)]);
    ticket(&mut conn, "still more", &[], "engine/src/rules.rs");
    assert_eq!(idle(&conn, at(3.0)), []);
    assert!(!home(&conn, at(3.0)).contains("Cloud capacity is idle"));
}

#[test]
fn tickets_the_cloud_cannot_take_leave_its_sessions_idle() {
    let mut conn = hub_with_cloud();
    set_claude(&mut conn, true);
    set_cloud(&mut conn, true, 1);
    let labels = ["machine:multivac"];
    ticket(&mut conn, "pinned", &labels, "engine/src/rules.rs");
    ticket(&mut conn, "refused", &[], "refused/file.rs");
    ticket(
        &mut conn,
        "codex",
        &["provider:codex"],
        "engine/src/rules.rs",
    );
    assert_eq!(idle(&conn, at(1.0)), [of("claude", 0, 1)]);
}

#[test]
fn a_provider_that_may_not_start_sessions_is_not_idle() {
    let mut conn = hub_with_cloud();
    add_codex(&mut conn, ignite_core::config::CODEX_CLIENT_VERSION);
    set_claude(&mut conn, true);

    // The cloud switch governs Claude only.
    set_cloud_policy(&mut conn, false, 2, 1);
    assert_eq!(idle(&conn, at(1.0)), [of("codex", 0, 1)]);
    set_cloud_policy(&mut conn, true, 2, 1);
    set_codex(&mut conn, true, 0);
    assert_eq!(idle(&conn, at(1.0)), [of("claude", 0, 2)]);
    set_claude(&mut conn, false);
    assert_eq!(idle(&conn, at(1.0)), []);
    set_claude(&mut conn, true);

    // Neither a cap of zero, a usage hold, a pause nor a silent launcher leaves capacity unused.
    set_cloud(&mut conn, true, 0);
    assert_eq!(idle(&conn, at(1.0)), []);
    set_cloud(&mut conn, true, 1);
    assert_eq!(idle(&conn, at(1.0)), [of("claude", 0, 1)]);
    hub::fleet::set_fleet_pause(&conn, FleetPause::Everything, at(1.0)).unwrap();
    assert_eq!(idle(&conn, at(1.0)), []);
    hub::fleet::set_fleet_pause(&conn, FleetPause::None, at(1.0)).unwrap();
    assert_eq!(idle(&conn, at(SILENT_S + 1.0)), []);
    hub::provider_usage::record(
        &conn,
        &ignite_core::fleet::ProviderSample {
            machine: "m-1".parse().unwrap(),
            provider: "claude".to_owned(),
            at: at(1.0),
            status: "ok".to_owned(),
            label: Some("Weekly · all models".to_owned()),
            percent_used: Some(100.0),
            resets_at: Some(at(86_400.0).to_string()),
            note: None,
        },
    )
    .unwrap();
    assert_eq!(idle(&conn, at(2.0)), []);
}
