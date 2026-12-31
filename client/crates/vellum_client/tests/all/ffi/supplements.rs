//! An app started as the installed app is (`vellum_client_new`) resumes a hosted match whose
//! seats bring an Attraction deck and sticker sheets, resumes one saved before decks could bring
//! either, and refuses one that lists two printings of the same Attraction.

use std::path::{Path, PathBuf};

use vellum_cards::CARDS;
use vellum_cards::names::ISLAND;
use vellum_client::session::{attraction_lists, decklist_records};
use vellum_engine::Seat;
use vellum_protocol::SupplementLists;
use vellum_session::{
    Format, Game, ReplayFile, SeatSupplement, SessionId, StartGame, StopsSetting,
};
use vellum_test_relay::TestRelay;

use super::app::TestApp;
use super::relay_play::on;

/// A new game that brings `supplements`, saved in `data` as an app that crashed left it.
fn save(data: &Path, supplements: Vec<SeatSupplement>, legal: bool) -> PathBuf {
    let start = StartGame {
        seed: 7,
        format: Format::CONSTRUCTED,
        decks: vec![vec![(60, ISLAND.to_owned())]; 2],
        humans: vec![Seat::P0],
        agents: vec![(Seat::P1, "greedy".to_owned())],
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
        supplements: if legal {
            supplements.clone()
        } else {
            Vec::new()
        },
    };
    let mut game = Game::new(&CARDS, &start, SessionId(0)).expect("the game deals");
    while game.next_view().is_some() {}
    let mut replay = game.replay().clone();
    replay.supplements = supplements;
    write(data, &replay)
}

/// Saves `replay` in `data` as the game that an app was playing when it crashed.
pub(super) fn write(data: &Path, replay: &ReplayFile) -> PathBuf {
    let dirs = vellum_shell::Dirs::new(data, data.join("logs"), vellum_shell::Profile::current());
    let replays = dirs.data.join("replays");
    std::fs::create_dir_all(&replays).expect("the replay folder is made");
    let path = replays.join("1.000000000-7.json");
    replay.save(&path).expect("the game saves");
    path
}

pub(super) fn listed(attractions: &[(u8, &str)], sheets: &[(u8, &str)]) -> SupplementLists {
    let owned = |list: &[(u8, &str)]| {
        (list.iter())
            .map(|&(copies, name)| (copies, name.to_owned()))
            .collect()
    };
    SupplementLists {
        attractions: owned(attractions),
        sticker_sheets: owned(sheets),
    }
}

pub(super) fn opened(lists: SupplementLists) -> SeatSupplement {
    SeatSupplement {
        pool: Some(lists.clone()),
        lists,
    }
}

/// Whether an app started on `data` shows the table of the game saved there, once it has shown
/// either the table or the main menu.
fn resumes(data: &Path) -> bool {
    let relay = TestRelay::start();
    let mut app = TestApp::start(on(relay.network()), data);
    app.wait_for("the table or the main menu", |app| {
        app.at_table() || app.shows("Single Player")
    });
    app.at_table()
}

#[test]
fn a_hosted_match_resumes_with_the_printings_each_seat_brought() {
    let data = tempfile::tempdir().expect("the data folder");
    let brought = vec![
        opened(listed(&[(2, "unf:218a"), (1, "unf:223b")], &[])),
        opened(listed(&[], &[(2, "sunf:7"), (1, "sunf:9")])),
    ];
    let path = save(data.path(), brought.clone(), true);
    assert!(resumes(data.path()));
    let saved = ReplayFile::load(&path, &CARDS).expect("the app left the save whole");
    assert_eq!(saved.supplements, brought);
    // The client has a record to draw each Attraction by when it is opened.
    let records = decklist_records(&attraction_lists(&saved.supplements));
    let records = serde_json::to_string(&records).expect("the records serialize");
    for name in ["Information Booth", "Pick-a-Beeble"] {
        assert!(records.contains(name), "no record of {name}");
    }
}

#[test]
fn a_match_with_two_printings_of_one_attraction_does_not_resume() {
    let data = tempfile::tempdir().expect("the data folder");
    let nine = [200, 201, 202, 204, 205, 206, 209, 211, 212];
    let mut attractions: Vec<_> = (nine.iter())
        .map(|number| (1, format!("unf:{number}a")))
        .collect();
    attractions.push((1, "unf:200b".to_owned()));
    let brought = SeatSupplement {
        lists: SupplementLists {
            attractions,
            sticker_sheets: Vec::new(),
        },
        pool: None,
    };
    save(data.path(), vec![brought], false);
    assert!(!resumes(data.path()));
}

#[test]
fn a_match_saved_with_no_supplements_resumes() {
    let data = tempfile::tempdir().expect("the data folder");
    let path = save(data.path(), Vec::new(), true);
    let text = std::fs::read_to_string(&path).expect("the save reads");
    assert!(!text.contains("supplements"));
    assert!(resumes(data.path()));
}
