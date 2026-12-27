//! Two installed apps, started through `vellum_client_new` and driven by presses, that reach
//! each other only through a local relay (`vellum_test_relay`), as two players do whose
//! networks block a direct path. A relay delivers a key's traffic only to the endpoint that
//! registered last, which no test over `MemoryLink` or with relays off can see.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::app::TestApp;
use vellum_client::multiplayer::connect::Connector;
use vellum_client::multiplayer::{Peers, connect_endpoints};
use vellum_link_iroh::{Endpoints, Network};
use vellum_test_relay::TestRelay;

/// The guest concedes once it has pressed this often, the number of decisions after which
/// `pair.rs` concedes a game that would last for minutes.
const CONCEDE_AFTER: usize = 40;
/// The seed of every game, whose first turns ask only what `TestApp::answer` can answer.
const SEED: u64 = 7;
/// How long a whole game may take, which only a hang reaches.
const GAME_LIMIT: Duration = Duration::from_secs(150);

/// An app whose endpoint is on `network`, connected as an installed app connects. Its rooms
/// deal every game from one seed, so that each run plays the same game.
pub(super) fn on(network: Network) -> Connector {
    Arc::new(move |live, data| {
        let endpoints = Arc::new(Endpoints::new(network.clone()));
        connect_endpoints(live, data, endpoints).room_seed(SEED)
    })
}

/// A host's and a guest's apps on one relay, each with a data folder of its own.
pub(super) struct Pair {
    pub(super) host: TestApp,
    pub(super) guest: TestApp,
    pub(super) host_dir: tempfile::TempDir,
    pub(super) guest_dir: tempfile::TempDir,
    pub(super) relay: TestRelay,
}

impl Pair {
    pub(super) fn start(relay: TestRelay) -> Self {
        let host_dir = tempfile::tempdir().expect("the host's data folder");
        let guest_dir = tempfile::tempdir().expect("the guest's data folder");
        let host = TestApp::start(on(relay.network()), host_dir.path());
        let guest = TestApp::start(on(relay.network()), guest_dir.path());
        Self {
            host,
            guest,
            host_dir,
            guest_dir,
            relay,
        }
    }

    /// Closes both apps and starts them again on the same data folders.
    fn restart(self) -> Self {
        let Self {
            host,
            guest,
            host_dir,
            guest_dir,
            relay,
        } = self;
        guest.close(guest_dir.path());
        host.close(host_dir.path());
        Self {
            host: TestApp::start(on(relay.network()), host_dir.path()),
            guest: TestApp::start(on(relay.network()), guest_dir.path()),
            host_dir,
            guest_dir,
            relay,
        }
    }
}

pub(super) fn open_multiplayer(app: &mut TestApp) {
    app.wait_for("the Multiplayer button", |app| app.shows("Multiplayer"));
    app.click("Multiplayer");
    app.wait_for("the Multiplayer page", |app| app.shows("Host game"));
}

/// Hosts a Dandân room from the Multiplayer page and returns its invite, once it has one.
pub(super) fn host_room(app: &mut TestApp) -> String {
    app.click("Host game");
    app.wait_for("the Dandân button", |app| app.shows("Dandân"));
    app.click("Dandân");
    app.wait_for("the room's invite", |app| app.shows("Copy invite link"));
    app.copy_invite()
}

/// Pastes `invite` and presses Join game.
pub(super) fn join(app: &mut TestApp, invite: &str) {
    app.open_invite(invite);
    app.wait_for("the Join button", |app| app.shows("Join game"));
    app.click("Join game");
}

pub(super) fn wait_joined(app: &mut TestApp) {
    app.wait_for("the guest's room", |app| {
        app.shows("Ready") && !app.shows("Host game")
    });
}

/// Readies the guest and starts the game, which both apps then show.
pub(super) fn start_game(pair: &mut Pair) {
    pair.guest.click("Ready");
    pair.host
        .wait_for("the guest ready", |app| app.can_press("Start"));
    pair.host.click("Start");
    pair.host.wait_for("the host's table", TestApp::at_table);
    pair.guest.wait_for("the guest's table", TestApp::at_table);
}

/// Goes from the room back to the Multiplayer page, which the host's room stays open behind.
fn back_out(app: &mut TestApp) {
    app.click("close");
    app.wait_for("the Multiplayer page", |app| app.shows("Host game"));
}

#[test]
fn a_guest_joins_while_both_apps_have_just_been_searching() {
    let _hook = crate::write_failures::hook_lock();
    let mut pair = Pair::start(TestRelay::start());
    open_multiplayer(&mut pair.host);
    let invite = host_room(&mut pair.host);
    open_multiplayer(&mut pair.guest);
    join(&mut pair.guest, &invite);
    wait_joined(&mut pair.guest);
    assert!(!Peers::load(pair.host_dir.path()).peers.is_empty());
    assert!(!Peers::load(pair.guest_dir.path()).peers.is_empty());

    // Both apps now have a past peer, so opening the page searches for its room at once.
    let mut pair = pair.restart();
    open_multiplayer(&mut pair.guest);
    open_multiplayer(&mut pair.host);
    host_room(&mut pair.host);
    pair.guest
        .wait_for("the host's open game", |app| app.shows("Open game 1"));
    pair.guest.click_in("Open game 1", "Join");
    wait_joined(&mut pair.guest);
    start_game(&mut pair);
}

#[test]
fn a_guest_joins_a_room_the_host_backed_out_of() {
    let _hook = crate::write_failures::hook_lock();
    let mut pair = Pair::start(TestRelay::start());
    open_multiplayer(&mut pair.host);
    let invite = host_room(&mut pair.host);
    back_out(&mut pair.host);
    open_multiplayer(&mut pair.guest);
    join(&mut pair.guest, &invite);
    wait_joined(&mut pair.guest);
}

#[test]
fn a_room_closed_and_opened_again_is_joined() {
    let _hook = crate::write_failures::hook_lock();
    let mut pair = Pair::start(TestRelay::start());
    open_multiplayer(&mut pair.host);
    let first = host_room(&mut pair.host);
    back_out(&mut pair.host);
    // Hosting again closes the first room and opens a new one on the same key.
    let second = host_room(&mut pair.host);
    assert_eq!(first, second);

    // Quitting closes the room. Continue opens it again, under the same invite.
    let mut pair = pair.restart();
    pair.host
        .wait_for("the host's Continue", |app| app.shows("Continue"));
    pair.host.click("Continue");
    pair.host
        .wait_for("the room again", |app| app.shows("Copy invite link"));
    assert_eq!(pair.host.copy_invite(), second);
    open_multiplayer(&mut pair.guest);
    join(&mut pair.guest, &second);
    wait_joined(&mut pair.guest);
    start_game(&mut pair);
}

#[test]
fn both_sides_quit_a_game_and_rejoin_it() {
    let _hook = crate::write_failures::hook_lock();
    let mut pair = Pair::start(TestRelay::start());
    open_multiplayer(&mut pair.host);
    let invite = host_room(&mut pair.host);
    open_multiplayer(&mut pair.guest);
    join(&mut pair.guest, &invite);
    wait_joined(&mut pair.guest);
    start_game(&mut pair);

    let mut pair = pair.restart();
    pair.host
        .wait_for("the host's Continue", |app| app.shows("Continue"));
    pair.host.click("Continue");
    pair.host.wait_for("the host's table", TestApp::at_table);
    open_multiplayer(&mut pair.guest);
    pair.guest.wait_for("Rejoin", |app| {
        app.names().iter().any(|n| n.starts_with("Rejoin"))
    });
    let rejoin = (pair.guest.names().into_iter())
        .find(|name| name.starts_with("Rejoin"))
        .expect("Rejoin is shown");
    pair.guest.click(&rejoin);
    pair.guest.wait_for("the guest's table", TestApp::at_table);
}

#[test]
fn a_whole_game_is_played_through_the_relay() {
    let _hook = crate::write_failures::hook_lock();
    whole_game(TestRelay::start());
}

#[test]
fn a_whole_game_is_played_through_a_relay_of_32_kilobytes_a_second() {
    let _hook = crate::write_failures::hook_lock();
    whole_game(TestRelay::throttled(32 * 1024));
}

fn whole_game(relay: TestRelay) {
    let mut pair = Pair::start(relay);
    open_multiplayer(&mut pair.host);
    let invite = host_room(&mut pair.host);
    open_multiplayer(&mut pair.guest);
    join(&mut pair.guest, &invite);
    wait_joined(&mut pair.guest);
    start_game(&mut pair);

    // `pair.rs` concedes a game that would last for minutes after some decisions.
    let mut presses = 0;
    let (mut host_cards, mut guest_cards) = (0, 0);
    let deadline = Instant::now() + GAME_LIMIT;
    while presses < CONCEDE_AFTER && !over(&pair.guest) {
        pair.host.answer(&mut host_cards);
        presses += usize::from(pair.guest.answer(&mut guest_cards));
        assert!(
            Instant::now() < deadline,
            "the game stalled after {presses} presses: the guest shows {:?}, the host {:?}",
            pair.guest.names(),
            pair.host.names()
        );
        // Let the threads that carry the game run.
        std::thread::yield_now();
    }
    if !over(&pair.guest) {
        concede(&mut pair.guest);
    }
    pair.guest.wait_for("the guest's defeat or victory", over);
    pair.host.wait_for("the host's defeat or victory", over);

    drop(pair.guest);
    drop(pair.host);
    for dir in [&pair.host_dir, &pair.guest_dir] {
        let journal = std::fs::read_to_string(dir.path().join("logs/vellum.jsonl"))
            .expect("the installed app writes a journal");
        for line in journal.lines() {
            let record: serde_json::Value = serde_json::from_str(line).expect("a journal record");
            assert_ne!(record["source"], "update", "{line}");
        }
    }
}

fn over(app: &TestApp) -> bool {
    app.shows("Victory") || app.shows("Defeat")
}

fn concede(app: &mut TestApp) {
    app.wait_for("the menu button", |app| app.can_press("Menu"));
    app.click("Menu");
    app.wait_for("Concede", |app| app.can_press("Concede"));
    app.click("Concede");
    app.wait_for("Confirm Concede", |app| app.shows("Confirm Concede"));
    app.click_in("menu footer", "Concede");
}
