//! Installed Single Player uses real session saves and sideboard submissions.

use std::path::Path;
use std::sync::{Arc, Mutex, Weak};

use vellum_client::ffi::VELLUM_POINTER_MOUSE;
use vellum_client::multiplayer::connect::Connector;
use vellum_protocol::match_play::{MatchChange, MatchPhase, MatchWins};
use vellum_protocol::protocol::{Side, ZoneName};
use vellum_session::{ReplayFile, Sessions};

use super::app::TestApp;
use super::relay_play::concede;

const SEED: u64 = 42;

#[derive(Default)]
struct Solo {
    session: Arc<Mutex<Weak<Sessions>>>,
}

impl Solo {
    fn start(&self, dir: &Path) -> TestApp {
        let session = Arc::clone(&self.session);
        let connector: Connector = Arc::new(move |live, _| {
            let live = live.with_scripted_opening(|seed| seed == SEED || seed == SEED + 2);
            *session.lock().unwrap() = Arc::downgrade(&live.sessions());
            live
        });
        let handoff = serde_json::json!({
            "menu": {"route": "home"},
            "start": {
                "deck": "legacy-lands",
                "opponentDeck": "legacy-eldrazi-aggro",
                "fair": false,
                "seed": SEED.to_string(),
            }
        });
        TestApp::start_with_handoff(connector, dir, handoff.to_string().as_bytes())
    }

    fn sessions(&self) -> Arc<Sessions> {
        self.session
            .lock()
            .unwrap()
            .upgrade()
            .expect("live sessions")
    }
}

fn choose_constructed(app: &mut TestApp) {
    app.wait_for("Single Player", |app| app.can_press("Single Player"));
    app.click("Single Player");
    app.wait_for("Constructed", |app| app.can_press("Constructed"));
    app.click("Constructed");
    app.wait_for("the game settings", |app| app.can_press("Start"));
}

fn opening(app: &mut TestApp, can_sideboard: bool) {
    let ready = |app: &TestApp| {
        app.can_press("Play")
            || app.can_press("Keep 7")
            || (can_sideboard && app.shows("sideboard editor"))
            || app.can_press("New Game")
    };
    app.wait_for("an opening decision or the game result", |app| {
        ready(app) || app.can_press("No Thanks")
    });
    if app.can_press("No Thanks") {
        app.click("No Thanks");
        app.wait_for("the game after the analytics choice", ready);
    }
    if app.shows("Play or draw?") {
        app.click("Play");
        app.wait_for("the opening hands or game result", |app| {
            app.can_press("Keep 7")
                || (can_sideboard && app.shows("sideboard editor"))
                || app.can_press("New Game")
        });
    }
}

fn sideboarding(app: &mut TestApp) {
    app.wait_for("the sideboard editor", |app| app.shows("sideboard editor"));
    // The editor can appear before the result banner starts on the next frame.
    // Wait for the banner to finish before sending a pointer down into the editor.
    app.frame();
    app.wait_for("the editor after the result banner", |app| {
        app.shows("sideboard editor") && !app.shows("game over")
    });
    assert!(!app.shows("New Game"));
}

#[test]
fn best_of_three_installed_solo_ante_sideboards_and_continues() {
    let _hook = crate::write_failures::hook_lock();
    let dir = tempfile::tempdir().expect("a temporary app directory");
    let solo = Solo::default();
    let mut app = solo.start(dir.path());
    start_ante_match(&mut app);

    let registered = solo
        .sessions()
        .current_replay()
        .expect("the opening replay");
    assert!(registered.ante);
    let first = solo.sessions().current().unwrap().view.match_view.unwrap();
    assert_eq!(
        first.wins,
        MatchWins {
            you: 1,
            opponent: 0
        }
    );
    assert!(first.readiness.opponent);
    let gained = first
        .changes
        .iter()
        .find_map(|change| match change {
            MatchChange::OwnershipTransfer {
                name,
                to: Side::YOU,
                ..
            } => Some(name.as_str()),
            _ => None,
        })
        .expect("the winner earns the opponent's ante card");
    assert!(
        !registered.sideboards[0]
            .iter()
            .any(|(_, name)| name == gained)
    );

    app.close(dir.path());
    let mut app = solo.start(dir.path());
    app.wait_for("Continue for the unfinished match", |app| {
        app.can_press("Continue")
    });
    app.click("Continue");
    sideboarding(&mut app);
    assert_eq!(
        solo.sessions()
            .current()
            .unwrap()
            .view
            .match_view
            .unwrap()
            .match_id,
        first.match_id
    );
    assert!(
        !app.can_press("Done"),
        "the won card makes the sideboard too large"
    );
    app.drag_copy("sideboard", gained, "main deck", VELLUM_POINTER_MOUSE);
    assert!(app.can_press("Done"));
    app.click("Done");

    concede_game_two(&mut app, &solo, gained);
    let second_break = solo.sessions().current().unwrap().view.match_view.unwrap();
    assert_eq!(
        second_break.wins,
        MatchWins {
            you: 1,
            opponent: 1
        }
    );
    assert!(second_break.readiness.opponent);
    let sideboard = second_break.sideboard.unwrap().opening.sideboard;
    app.drag_copy(
        "sideboard",
        &sideboard[0].1,
        "main deck",
        VELLUM_POINTER_MOUSE,
    );
    assert!(app.can_press("Done"));
    app.click("Done");

    opening(&mut app, false);
    if app.can_press("Keep 7") {
        app.click("Keep 7");
    }
    app.wait_for("the match victory and its final score", |app| {
        app.shows("Match Victory") && app.shows("2–1") && app.can_press("New Game")
    });
    assert!(!app.shows("Done"));
    let final_view = solo.sessions().current().unwrap().view.match_view.unwrap();
    assert_eq!(final_view.match_id, first.match_id);
    assert_eq!(final_view.phase, MatchPhase::Finished);
    assert_eq!(final_view.game_number, 3);
    assert_eq!(solo.sessions().current_replay().unwrap().seed, SEED + 2);

    check_fresh_game(&mut app, &solo, &registered);
    app.close(dir.path());
}

fn start_ante_match(app: &mut TestApp) {
    choose_constructed(app);
    app.click("Best of 3");
    app.click("Ante");
    app.click("Start");
    opening(app, true);
    if app.can_press("Keep 7") {
        app.click("Keep 7");
    }
    sideboarding(app);
}

fn concede_game_two(app: &mut TestApp, solo: &Solo, gained: &str) {
    opening(app, false);
    assert!(app.can_press("Keep 7"));
    let second = solo.sessions().current_replay().expect("the second replay");
    assert_eq!(second.seed, SEED + 1);
    assert_eq!(
        second.decks[0]
            .iter()
            .find(|(_, name)| name == gained)
            .map(|(count, _)| *count),
        Some(1)
    );
    let view = solo.sessions().current().unwrap().view;
    for side in [Side::YOU, Side::OPPONENT] {
        assert_eq!(
            view.objects
                .iter()
                .filter(|card| {
                    card.zone == ZoneName::Ante && card.owner == side && card.name.is_some()
                })
                .count(),
            1
        );
    }
    concede(app);
    sideboarding(app);
}

fn check_fresh_game(app: &mut TestApp, solo: &Solo, registered: &ReplayFile) {
    app.click("New Game");
    app.wait_for("the start screen after the match", |app| app.shows("start"));
    if !app.can_press("Start") {
        choose_constructed(app);
    }
    app.click("Best of 1");
    app.click("Start");
    app.wait_for("the restarted app's analytics choice", |app| {
        app.can_press("No Thanks")
    });
    app.click("No Thanks");
    opening(app, false);
    if app.can_press("Keep 7") {
        app.click("Keep 7");
    }
    app.wait_for("the single-game result", |app| {
        app.shows("Victory") && app.can_press("New Game")
    });
    assert!(!app.shows("Done"));
    assert!(solo.sessions().current().unwrap().view.match_view.is_none());
    let fresh = solo
        .sessions()
        .current_replay()
        .expect("the new game's replay");
    assert_eq!(fresh.decks, registered.decks);
    assert_eq!(fresh.sideboards, registered.sideboards);
}
