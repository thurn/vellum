//! Two installed apps, started through `vellum_client_new` and driven by presses, that reach
//! each other only through a local relay (`vellum_test_relay`), as two players do whose
//! networks block a direct path. A relay delivers a key's traffic only to the endpoint that
//! registered last, which no test over `MemoryLink` or with relays off can see.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::app::TestApp;
use vellum_client::multiplayer::connect::Connector;
use vellum_client::multiplayer::{Peers, connect_endpoints};
use vellum_link_iroh::{Endpoints, Network};
use vellum_session::{ReplayFile, is_backup_generation};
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
    host_room_with(app, "Dandân", &[])
}

fn host_room_with(app: &mut TestApp, format: &str, options: &[&str]) -> String {
    app.click("Host game");
    app.wait_for("the room settings", |app| app.can_press(format));
    for option in options {
        app.click(option);
    }
    app.click(format);
    app.wait_for("the room's invite", |app| app.can_press("Copy invite link"));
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

#[test]
fn best_of_three_relay_rejoins_a_locked_seat_and_plays_again() {
    use vellum_client::ffi::VELLUM_POINTER_MOUSE;

    let _hook = crate::write_failures::hook_lock();
    let mut pair = Pair::start(TestRelay::start());
    open_multiplayer(&mut pair.host);
    let invite = host_room_with(&mut pair.host, "Constructed", &["Best of 3", "Ante"]);
    join(&mut pair.guest, &invite);
    wait_joined(&mut pair.guest);
    for app in [&mut pair.host, &mut pair.guest] {
        assert!(app.shows("Best of 3") && app.shows("Ante on"));
        pick_lands(app);
    }
    start_game(&mut pair);
    keep_opening_hands(&mut pair);

    concede(&mut pair.host);
    for app in [&mut pair.host, &mut pair.guest] {
        app.wait_for("the first sideboard break", |app| {
            app.shows("sideboard editor") && !app.shows("game over")
        });
        assert!(!app.shows("New Game"));
    }
    assert_editor_score(&pair.host, [0, 1]);
    assert_editor_score(&pair.guest, [1, 0]);
    pair.guest.click("View Battlefield");
    pair.guest.wait_for("the game-one battlefield", |app| {
        app.can_press("Return to Sideboard")
    });
    pair.guest.click("Return to Sideboard");
    pair.guest.wait_for("the guest's opening split", |app| {
        app.shows("Sideboard 16/15")
    });
    assert!(!pair.guest.can_press("Done"));
    pair.guest.drag_copy(
        "sideboard",
        "Disruptor Flute",
        "main deck",
        VELLUM_POINTER_MOUSE,
    );
    assert!(pair.guest.shows("Main deck 62/60") && pair.guest.shows("Sideboard 15/15"));
    pair.guest.click("Done");
    pair.guest.wait_for("the guest's locked draft", |app| {
        app.shows("Waiting on Your Opponent")
    });
    assert!(pair.host.shows("Main deck 60/60") && pair.host.shows("Sideboard 15/15"));

    let mut pair = pair.restart();
    continue_match(&mut pair.host);
    pair.host
        .wait_for("the host's open draft", |app| app.can_press("Done"));
    continue_match(&mut pair.guest);
    pair.guest.wait_for("the guest's restored lock", |app| {
        app.shows("Waiting on Your Opponent")
    });
    assert!(!pair.guest.can_press("Done"));
    assert_editor_score(&pair.host, [0, 1]);
    assert_editor_score(&pair.guest, [1, 0]);

    pair.host.drag_copy(
        "sideboard",
        "Grafdigger's Cage",
        "main deck",
        VELLUM_POINTER_MOUSE,
    );
    assert!(pair.host.shows("Main deck 61/60") && pair.host.shows("Sideboard 14/15"));
    pair.host.click("Done");
    pair.host.wait_for("the host's game-two choice", |app| {
        app.shows("Play or draw?") && app.can_press("Play")
    });
    pair.guest.wait_for("the guest's game two", |app| {
        app.shows("Your opponent is choosing which player will play first.")
    });
    assert!(!pair.host.shows("sideboard editor") && !pair.guest.shows("sideboard editor"));
    pair.host.click("Play");
    keep_opening_hands(&mut pair);
    for (app, score) in [
        (&mut pair.host, "Game 2 · 0–1"),
        (&mut pair.guest, "Game 2 · 1–0"),
    ] {
        app.wait_for("the game-two score", |app| app.shows(score));
    }

    concede(&mut pair.host);
    for (app, result, score) in [
        (&mut pair.host, "Match Defeat", "0–2"),
        (&mut pair.guest, "Match Victory", "2–0"),
    ] {
        app.wait_for(result, |app| {
            assert!(
                !app.shows("sideboard editor"),
                "a clincher must end the match"
            );
            app.shows(result) && app.shows(score) && app.can_press("New Game")
        });
        app.click("New Game");
    }
    play_again(&mut pair);
    pair.guest.close(pair.guest_dir.path());
    pair.host.close(pair.host_dir.path());

    assert_match_replays(pair.host_dir.path());
}

fn continue_match(app: &mut TestApp) {
    app.wait_for("Continue for the unfinished match", |app| {
        app.can_press("Continue")
    });
    app.click("Continue");
}

fn play_again(pair: &mut Pair) {
    pair.host
        .wait_for("the completed room", |app| app.can_press("Play again"));
    pair.host.click("Play again");
    pair.host
        .wait_for("the reopened room", |app| app.shows("Start"));
    assert!(!pair.host.can_press("Start"), "the guest must ready again");
    wait_joined(&mut pair.guest);
    start_game(pair);
    keep_opening_hands(pair);
    for app in [&mut pair.host, &mut pair.guest] {
        app.wait_for("game one of a fresh match", |app| app.shows("Game 1 · 0–0"));
    }
}

fn assert_editor_score(app: &TestApp, expected: [u8; 2]) {
    let names = app.names();
    let scores: Vec<u8> = names
        .iter()
        .filter_map(|name| name.rsplit_once("  ")?.1.parse().ok())
        .collect();
    assert_eq!(scores, expected, "sideboard score in {names:?}");
}

fn assert_match_replays(data: &Path) {
    let mut paths: Vec<_> = std::fs::read_dir(data.join("replays"))
        .expect("the installed host saves its games")
        .map(|entry| entry.expect("a replay entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter(|path| !is_backup_generation(path))
        .collect();
    paths.sort_unstable();
    let [first, second, fresh] = paths.as_slice() else {
        panic!("expected two match games and one fresh game, got {paths:?}");
    };
    let read = |path: &Path| -> ReplayFile {
        let file = std::fs::File::open(path).expect("the replay opens");
        serde_json::from_reader(file).expect("the host's replay reads")
    };
    let [first, second, fresh] = [first, second, fresh].map(|path| read(path));
    assert!(first.ante && second.ante && fresh.ante);
    let first_match = first.match_game.as_ref().expect("the first match");
    let second_match = second.match_game.as_ref().expect("game two of the match");
    let fresh_match = fresh.match_game.as_ref().expect("the fresh match");
    assert_eq!(first_match.opening, second_match.opening);
    assert_ne!(first_match.opening, fresh_match.opening);
    assert_eq!(
        [first_match.number, second_match.number, fresh_match.number],
        [1, 2, 1]
    );
    assert_ne!(first.seed, second.seed);

    let copies = |deck: &[(u8, String)], name| {
        deck.iter()
            .filter_map(|(count, card)| (card == name).then_some(*count))
            .sum::<u8>()
    };
    assert_eq!(copies(&second.decks[0], "Grafdigger's Cage"), 1);
    assert_eq!(copies(&second.decks[1], "Disruptor Flute"), 3);
    assert_eq!(fresh.decks, first.decks);
    assert_eq!(fresh.sideboards, first.sideboards);
}

/// Let both seats keep their opening hands before conceding a game.
fn keep_opening_hands(pair: &mut Pair) {
    let deadline = Instant::now() + super::app::WAIT;
    let (mut host_kept, mut guest_kept) = (false, false);
    while !host_kept || !guest_kept {
        for (app, kept) in [
            (&mut pair.host, &mut host_kept),
            (&mut pair.guest, &mut guest_kept),
        ] {
            app.frame();
            if app.can_press("Play") {
                app.click("Play");
            }
            if !*kept && app.can_press("Keep 7") {
                app.click("Keep 7");
                *kept = true;
            }
        }
        assert!(
            Instant::now() < deadline,
            "opening hands stalled: host {:?}, guest {:?}",
            pair.host.names(),
            pair.guest.names()
        );
        std::thread::yield_now();
    }
}

fn pick_lands(app: &mut TestApp) {
    app.click("YOUR DECK");
    app.wait_for("the Lands deck", |app| app.can_press("Lands"));
    app.click("Lands");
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

pub(super) fn concede(app: &mut TestApp) {
    app.wait_for("the menu button", |app| app.can_press("Menu"));
    app.click("Menu");
    app.wait_for("Concede", |app| app.can_press("Concede"));
    app.click("Concede");
    app.wait_for("Confirm Concede", |app| app.shows("Confirm Concede"));
    app.click_in("menu footer", "Concede");
}
