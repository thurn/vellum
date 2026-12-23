//! Every way a join can fail ends in a notice on the guest's screen, in two apps that reach
//! each other only through a local relay (`relay_play`).

use std::sync::Arc;

use super::app::TestApp;
use super::relay_play::{Pair, host_room, join, on, open_multiplayer, start_game, wait_joined};
use vellum_client::multiplayer::connect::{Connector, guest, open_endpoint, probe_iroh};
use vellum_client::multiplayer::{connect, host};
use vellum_link_iroh::{Endpoints, Network};
use vellum_test_relay::TestRelay;

/// Waits until the guest is told `notice` and can press Join game again.
fn wait_notice(app: &mut TestApp, notice: &str) {
    app.wait_for(notice, |app| {
        app.shows(notice) && app.can_press("Join game")
    });
}

/// An app on `network` whose release commit is `version`, as two installs of different
/// releases have. A test build names no commit of its own.
fn released(network: Network, version: &'static str) -> Connector {
    Arc::new(move |live, data| {
        let endpoints = Arc::new(Endpoints::new(network.clone()));
        let (hosting, joining) = (Arc::clone(&endpoints), Arc::clone(&endpoints));
        let probe = probe_iroh(endpoints, data.clone());
        connect(
            live,
            data,
            move |key| open_endpoint(&hosting, key),
            move |data| {
                let mut guest = guest(Arc::clone(&joining), data);
                guest.version = Some(version.to_owned());
                guest
            },
            probe,
        )
        .hosting_timing(host::Timing::default(), Some(version.to_owned()))
    })
}

#[test]
fn an_invite_that_is_not_one_says_so() {
    let _hook = crate::write_failures::hook_lock();
    let relay = TestRelay::start();
    let dir = tempfile::tempdir().expect("a data folder");
    let mut app = TestApp::start(on(relay.network()), dir.path());
    open_multiplayer(&mut app);
    app.click("invite");
    app.type_text("nonsense");
    app.wait_for("the Join button", |app| app.can_press("Join game"));
    app.click("Join game");
    wait_notice(&mut app, "That invite isn't valid.");
}

#[test]
fn a_guest_without_a_relay_is_told_it_is_offline() {
    let _hook = crate::write_failures::hook_lock();
    let relay = TestRelay::start();
    let gone = TestRelay::start();
    let unreachable = gone.network();
    drop(gone);
    let host_dir = tempfile::tempdir().expect("the host's data folder");
    let guest_dir = tempfile::tempdir().expect("the guest's data folder");
    let mut host = TestApp::start(on(relay.network()), host_dir.path());
    let mut guest = TestApp::start(on(unreachable), guest_dir.path());
    open_multiplayer(&mut host);
    let invite = host_room(&mut host);
    open_multiplayer(&mut guest);
    join(&mut guest, &invite);
    wait_notice(&mut guest, "You're offline.");
}

#[test]
fn a_join_of_a_host_that_has_quit_says_it_is_not_answering() {
    let _hook = crate::write_failures::hook_lock();
    let mut pair = Pair::start(TestRelay::start());
    open_multiplayer(&mut pair.host);
    let invite = host_room(&mut pair.host);
    let Pair {
        host,
        mut guest,
        host_dir,
        ..
    } = pair;
    host.close(host_dir.path());
    open_multiplayer(&mut guest);
    join(&mut guest, &invite);
    wait_notice(&mut guest, "The host isn't answering.");
}

#[test]
fn a_third_player_is_told_the_game_is_full_and_then_that_it_has_started() {
    let _hook = crate::write_failures::hook_lock();
    let mut pair = Pair::start(TestRelay::start());
    open_multiplayer(&mut pair.host);
    let invite = host_room(&mut pair.host);
    open_multiplayer(&mut pair.guest);
    join(&mut pair.guest, &invite);
    wait_joined(&mut pair.guest);

    let dir = tempfile::tempdir().expect("the third player's data folder");
    let mut third = TestApp::start(on(pair.relay.network()), dir.path());
    open_multiplayer(&mut third);
    join(&mut third, &invite);
    wait_notice(&mut third, "This game is full.");

    start_game(&mut pair);
    third.click("Join game");
    wait_notice(&mut third, "This game has already started.");
}

#[test]
fn a_guest_of_another_version_is_told_both_need_the_same() {
    let _hook = crate::write_failures::hook_lock();
    let relay = TestRelay::start();
    let host_dir = tempfile::tempdir().expect("the host's data folder");
    let guest_dir = tempfile::tempdir().expect("the guest's data folder");
    let mut host = TestApp::start(released(relay.network(), "old"), host_dir.path());
    let mut guest = TestApp::start(released(relay.network(), "new"), guest_dir.path());
    open_multiplayer(&mut host);
    let invite = host_room(&mut host);
    open_multiplayer(&mut guest);
    join(&mut guest, &invite);
    wait_notice(&mut guest, "Both players need the same version of Vellum.");
}
