//! A player of a mode whose decks are built from opened cards chooses Attractions and sticker
//! sheets on the start screen of an app started as the installed app is.

use std::path::Path;
use std::sync::{Arc, Mutex, Weak};

use vellum_client::app::AppModes;
use vellum_client::session::{ModeFactory, Selection};
use vellum_module::{AssignedDeck, Assignment, BuiltList, Deck, DeckRole, Format, Mode, Modes};
use vellum_protocol::{COMMANDER_FORMAT, SupplementLists};
use vellum_session::Sessions;

use super::app::TestApp;

/// Each player opened three of one printing of Balloon Stand and two of the first sheet, and
/// brings one of each unless they choose otherwise. It takes the place of the Commander mode,
/// since the menu names only the shipped modes.
const OPENED: Mode = Mode {
    limited: true,
    assign: Some(|input, _| {
        let list = |role, count, name: &str| BuiltList {
            role,
            cards: vec![(count, name.to_owned())],
        };
        Ok((input.seats.iter())
            .map(|choice| Assignment {
                seat: choice.seat,
                deck: AssignedDeck::Limited {
                    lists: vec![
                        list(DeckRole::Commander, 1, "Adeline, Resplendent Cathar"),
                        list(DeckRole::Library, 99, "Plains"),
                        list(DeckRole::StickerSheets, 1, "sunf:1"),
                    ],
                    opened: vec![
                        list(DeckRole::Attractions, 3, "unf:200a"),
                        list(DeckRole::StickerSheets, 2, "sunf:1"),
                    ],
                },
            })
            .collect())
    }),
    ..Mode::new(
        COMMANDER_FORMAT,
        vellum_module::Msg::screen_multiplayer,
        Format::commander(),
        &[Deck {
            key: "commander-adeline",
            title: "Adeline",
            lists: &[],
        }],
    )
};

fn modes() -> AppModes {
    AppModes {
        games: ModeFactory::new(
            |id| Selection::find(id, &Modes::new(&[OPENED]).expect("one mode"), &[]),
            &[(COMMANDER_FORMAT, "opened-v1")],
        ),
        ..AppModes::default()
    }
}

const PAGE: &str = "Attractions and stickers";
const SHEET: &str = "Add 1. Eldrazi Guacamole Tightrope";

fn press(app: &mut TestApp, name: &str) {
    app.wait_for(name, |app| app.can_press(name));
    app.click(name);
}

/// The app on the setup page of the mode, against one AI player.
fn setup(dir: &Path) -> (TestApp, Arc<Mutex<Weak<Sessions>>>) {
    let sessions = Arc::<Mutex<Weak<Sessions>>>::default();
    let held = Arc::clone(&sessions);
    let handoff = serde_json::json!({
        "menu": {"route": COMMANDER_FORMAT},
        "start": {
            "format": COMMANDER_FORMAT,
            "commander": "commander-adeline",
            "opponents": 1,
            "fair": false,
            "seed": "42",
        }
    });
    let mut app = TestApp::start_assembled(
        Arc::new(move |live, _| {
            *held.lock().unwrap() = Arc::downgrade(&live.sessions());
            live
        }),
        dir,
        handoff.to_string().as_bytes(),
        modes(),
    );
    press(&mut app, PAGE);
    (app, sessions)
}

fn done(app: &mut TestApp) {
    press(app, "Done");
    app.wait_for("the setup", |app| app.can_press("Start"));
}

/// Starts the game, and answers the question a first game asks about analytics.
fn play(app: &mut TestApp) {
    press(app, "Start");
    press(app, "No Thanks");
    app.wait_for("the table", TestApp::at_table);
}

/// What the player brought to the game being played.
fn brought(sessions: &Mutex<Weak<Sessions>>) -> SupplementLists {
    let sessions = sessions.lock().unwrap().upgrade().expect("live sessions");
    let replay = sessions.current_replay().expect("a game is played");
    replay.supplements[0].lists.clone()
}

#[test]
fn an_opened_printing_and_sheet_are_brought_twice_and_kept_with_the_deck() {
    let data = tempfile::tempdir().expect("the data folder");
    let (mut app, sessions) = setup(data.path());
    press(&mut app, "Balloon Stand");
    let add = "Add Balloon Stand (2, 6)";
    press(&mut app, add);
    app.wait_for("too few Attractions", |app| {
        app.shows("Done") && !app.can_press("Done")
    });
    press(&mut app, add);
    press(&mut app, add);
    press(&mut app, "0 sticker sheets");
    press(&mut app, SHEET);
    press(&mut app, SHEET);
    done(&mut app);
    // The page opens again on the same printings.
    press(&mut app, PAGE);
    app.wait_for("the lists kept", |app| app.can_press("3 Attractions"));
    done(&mut app);
    play(&mut app);
    assert_eq!(
        brought(&sessions),
        SupplementLists {
            attractions: vec![(3, "unf:200a".to_owned())],
            sticker_sheets: vec![(2, "sunf:1".to_owned())],
        }
    );
}

#[test]
fn a_player_who_chooses_no_sheets_brings_none() {
    let data = tempfile::tempdir().expect("the data folder");
    let (mut app, sessions) = setup(data.path());
    done(&mut app);
    play(&mut app);
    assert_eq!(brought(&sessions), SupplementLists::default());
}

#[test]
fn a_sheet_that_was_not_opened_is_refused_with_the_reason() {
    let data = tempfile::tempdir().expect("the data folder");
    let (mut app, _) = setup(data.path());
    press(&mut app, "0 sticker sheets");
    press(&mut app, "Add 2. Trendy Circus Pirate");
    done(&mut app);
    press(&mut app, "Start");
    app.wait_for("the reason", |app| {
        app.shows("The list has more copies of sticker sheet 2 than were opened")
    });
    assert!(!app.at_table());
}
