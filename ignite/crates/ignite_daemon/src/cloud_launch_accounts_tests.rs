//! Two accounts' launchers in one daemon, over the launcher rig of `cloud_launch_tests.rs`.

use super::tests::{CONFIG, LAUNCH_OUTPUT, Rig};
use super::*;

/// The account the `claude` process of invocation `n` was started with.
fn account(rig: &Rig, n: u32) -> String {
    fs::read_to_string(rig.dir.join(format!("account.{n}"))).unwrap()
}

fn offered(rig: &Rig) -> Vec<String> {
    let asks = lock(&rig.hub.asks);
    let room = asks.last().unwrap().room.as_ref().unwrap();
    room.providers.iter().map(|p| p.name.clone()).collect()
}

/// A reservation the hub made for the account `claude-b`.
fn reserve_second(rig: &Rig) {
    rig.reserve();
    let mut next = lock(&rig.hub.next);
    let Some(NextReply::Reserved(reservation)) = next.last_mut() else {
        panic!("{next:?}");
    };
    reservation.provider = Some("claude-b".to_owned());
}

#[test]
fn cloud_launch_e2e_each_account_uses_its_own_login_environment_and_state() {
    let first = Rig::new("accounts");
    let second = first.account("claude-b");
    reserve_second(&second);
    second.script(
        1,
        r#"{"type":"result","subtype":"success","result":"trig_01AbCdEfGhIjKlMnOpQrStUv"}"#,
        0,
    );
    second.script(2, LAUNCH_OUTPUT, 0);
    second.launcher.round().unwrap();

    // The create turn, the launch turn and the prompt all ran as the second account.
    assert_eq!(second.invocations(), 3);
    assert!((1..=3).all(|n| account(&second, n) == "second"));
    let create = fs::read_to_string(second.dir.join("args.1")).unwrap();
    assert!(
        create.contains("env_b") && create.contains("claude-light-b"),
        "{create}"
    );
    assert_eq!(
        lock(&second.hub.routines).keys().collect::<Vec<_>>(),
        ["claude-b.light"]
    );
    assert_eq!(second.launcher.followed().len(), 1);
    assert_eq!(offered(&second), ["claude-b"]);

    // A restarted daemon gives the session back to its own account's launcher only.
    let first = first.restart();
    let second = second.restart();
    assert!(first.launcher.followed().is_empty());
    assert_eq!(second.launcher.followed().len(), 1);

    // At its own cap the second account asks for nothing, while the first still asks.
    let asked = lock(&second.hub.asks).len();
    second.open(Some(1.0), Some(1.0));
    let note = second.launcher.round().unwrap().unwrap();
    assert!(
        note.contains("claude-b is at its cap of 1 sessions"),
        "{note}"
    );
    assert_eq!(lock(&second.hub.asks).len(), asked);
    first.launcher.round().unwrap();
    assert_eq!(offered(&first), ["claude"]);
}

#[test]
fn an_account_without_its_login_file_starts_no_session() {
    let text = CONFIG.replace(
        "env = { TEST_ACCOUNT",
        "require_file = \"/no/such/login\"\nenv = { TEST_ACCOUNT",
    );
    let mut rig = Rig::new("accounts-login").account("claude-b");
    rig.launcher.config = Config::parse("ignite.toml", &text).unwrap();
    let note = rig.launcher.round().unwrap().unwrap();
    assert!(note.contains("/no/such/login is missing"), "{note}");
    assert!(lock(&rig.hub.asks).is_empty());
}

#[test]
fn every_configured_account_has_a_launcher_and_a_loop_of_its_own() {
    let config = Config::parse("ignite.toml", CONFIG).unwrap();
    assert_eq!(CloudLauncher::providers(&config), ["claude", "claude-b"]);
    let first = Rig::new("accounts-loops");
    assert_eq!(first.launcher.loop_name(), LOOP);
    assert_eq!(
        first.account("claude-b").launcher.loop_name(),
        "ignite-cloud-launch-claude-b"
    );
}
