//! Attraction decks and sticker sheets from a mode or a request, through the deal, the save, a
//! later game of the match and back, with what the other seat is shown of them.

use vellum_card_names::names::{FOREST, ISLAND, SWAMP};
use vellum_cards::CARDS;
use vellum_module::{
    AssignedDeck, Assignment, BuiltList, Deck, DeckList, DeckRole, Format, Mode, Seat,
};
use vellum_protocol::ipc::SubmitSideboardRequest;
use vellum_protocol::{MatchLength, SelectedMode, SessionError, StartRequest, SupplementLists};
use vellum_session::replay::Entry;
use vellum_session::{
    CandidateIndex, Game, PlayerView, ReplayFile, SessionId, Sessions, StartGame, Status,
    StopsSetting,
};

use crate::common::english;

const SESSION: SessionId = SessionId(0);

/// The host opened four Attractions and plays three, two of them the same printing. The other
/// seat opened sheets alone.
const LIMITED: Mode = Mode {
    limited: true,
    assign: Some(|input, _| {
        let list = |role, cards: &[(u8, &str)]| BuiltList {
            role,
            cards: (cards.iter())
                .map(|&(count, name)| (count, name.to_owned()))
                .collect(),
        };
        let host = AssignedDeck::Limited {
            lists: vec![
                list(DeckRole::Library, &[(60, ISLAND)]),
                list(DeckRole::Attractions, &[(2, "unf:218a"), (1, "unf:223b")]),
            ],
            opened: vec![list(
                DeckRole::Attractions,
                &[(2, "unf:218a"), (1, "unf:223b"), (1, "unf:218d")],
            )],
        };
        let other = AssignedDeck::Limited {
            lists: vec![
                list(DeckRole::Library, &[(60, FOREST)]),
                list(DeckRole::StickerSheets, &[(2, "sunf:7"), (1, "sunf:9")]),
            ],
            opened: vec![list(
                DeckRole::StickerSheets,
                &[(2, "sunf:7"), (2, "sunf:9")],
            )],
        };
        let decks = [host, other];
        Ok((input.seats.iter().zip(decks))
            .map(|(choice, deck)| Assignment {
                seat: choice.seat,
                deck,
            })
            .collect())
    }),
    ..Mode::new(
        "opened",
        vellum_module::Msg::screen_multiplayer,
        Format::CONSTRUCTED,
        &[Deck {
            key: "pool",
            title: "Pool",
            lists: &[],
        }],
    )
};

const LANDS: Mode = Mode::new(
    "lands",
    vellum_module::Msg::screen_multiplayer,
    Format::CONSTRUCTED,
    &[Deck {
        key: "pool",
        title: "Pool",
        lists: &[DeckList {
            role: DeckRole::Library,
            cards: &[(60, ISLAND)],
        }],
    }],
);

fn request(mode: &Mode) -> StartRequest {
    StartRequest {
        match_length: MatchLength::One,
        mode: Some(SelectedMode {
            id: mode.id.as_str().to_owned(),
            options: [].into(),
            module: None,
        }),
        format: None,
        opponents: Some(1),
        deck: "pool".to_owned(),
        opponent_deck: None,
        agent: "greedy".to_owned(),
        seed: Some(7),
        fair: false,
        work: None,
        ante: false,
        supplements: Vec::new(),
    }
}

fn lists(attractions: &[&str], sheets: impl IntoIterator<Item = u8>) -> SupplementLists {
    SupplementLists {
        attractions: (attractions.iter())
            .map(|&print| (1, print.to_owned()))
            .collect(),
        sticker_sheets: (sheets.into_iter())
            .map(|n| (1, format!("sunf:{n}")))
            .collect(),
    }
}

fn json(view: &PlayerView) -> serde_json::Value {
    let mut value = serde_json::to_value(view).unwrap();
    value.as_object_mut().unwrap().remove("script");
    value
}

fn refusal(result: Result<SessionId, SessionError>) -> String {
    match result {
        Err(SessionError::Deck { reason }) => english(&reason),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_save_restores_the_printings_the_pools_the_order_and_what_each_seat_sees() {
    let mut start = StartGame::from_mode_request(&CARDS, &LIMITED, &request(&LIMITED)).unwrap();
    start.humans = vec![Seat::P0, Seat::P1];
    start.agents.clear();
    let mut game = Game::new(&CARDS, &start, SESSION).unwrap();
    while game.next_view().is_some() {}
    // The flip's winner says who plays first, and then the sheets are chosen.
    assert!(
        !json(&game.view_for(Seat::P0))
            .to_string()
            .contains("stickerSheets")
    );
    let first = [Seat::P0, Seat::P1]
        .into_iter()
        .find_map(|seat| match game.view_for(seat).status {
            Status::Deciding { decision } => Some(decision.id),
            _ => None,
        })
        .expect("a human won the flip");
    game.choose(game.answer(first, CandidateIndex(0)).unwrap());
    while game.next_view().is_some() {}

    let bytes = game.replay().to_bytes().unwrap();
    let saved: ReplayFile = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(saved.supplements, start.supplements);
    assert_eq!(
        serde_json::to_value(&saved.supplements[0]).unwrap(),
        serde_json::json!({
            "attractions": [[2, "unf:218a"], [1, "unf:223b"]],
            "pool": {"attractions": [[2, "unf:218a"], [1, "unf:223b"], [1, "unf:218d"]]},
        })
    );
    let (mut restored, _) = Game::from_replay(&CARDS, &saved, SESSION).unwrap();
    while restored.next_view().is_some() {}

    // Nobody may see the order, so it is read from the state.
    let order = |game: &Game| -> Vec<u8> {
        let state = game.large().expect("a game with Attractions is large");
        (state.attraction_deck(Seat::P0).into_iter())
            .map(|slot| state.attraction_lights(game.table(), slot).mask())
            .collect()
    };
    let mut dealt = order(&game);
    assert_eq!(order(&restored), dealt);
    dealt.sort_unstable();
    assert_eq!(dealt, [34, 34, 42], "two of 218a and one of 223b");
    for seat in [Seat::P0, Seat::P1] {
        assert_eq!(json(&game.view_for(seat)), json(&restored.view_for(seat)));
    }

    // The other seat learns how many Attractions there are and which sheets were chosen.
    let view = json(&game.view_for(Seat::P1));
    let text = view.to_string();
    for hidden in ["Information Booth", "Pick-a-Beeble", "218a", "223b", "218d"] {
        assert!(!text.contains(hidden), "the other seat is shown {hidden}");
    }
    assert!(text.contains("\"attractionDeck\":3"));
    assert!(text.contains("\"stickerSheets\":[7,7,9]"));
    let host = json(&game.view_for(Seat::P0)).to_string();
    assert!(host.contains("\"stickerSheets\":[7,7,9]"));
    assert!(!host.contains("Information Booth"));
}

#[test]
fn a_request_brings_exact_printings_and_a_refused_one_keeps_the_game() {
    let sessions = Sessions::new(&CARDS, None, |_| {}).on_calling_thread();
    let mut asked = request(&LANDS);
    asked.supplements = vec![None, Some(lists(&[], 1..=10))];
    let first = sessions
        .start_mode_with_choices(&asked, &LANDS, &mut |_, _, _| unreachable!())
        .unwrap();
    let kept = sessions.current_replay().unwrap().supplements;
    assert!(kept[0].is_empty());
    assert_eq!(Some(&kept[1].lists), asked.supplements[1].as_ref());
    let update = sessions.current().unwrap();
    if let Status::Deciding { decision } = &update.view.status
        && json(&update.view)["players"][1]
            .get("stickerSheets")
            .is_none()
    {
        sessions.choose(decision.id, CandidateIndex(0)).unwrap();
    }
    let view = sessions.current().unwrap().view;
    let sheets = &view.players.seats[1].sticker_sheets;
    assert_eq!(sheets.len(), 3, "three of the ten are chosen");

    let nine = [
        "unf:200a", "unf:201a", "unf:202a", "unf:204a", "unf:205a", "unf:206a", "unf:209a",
        "unf:211a", "unf:212a",
    ];
    let repeated = [&nine[..], &["unf:200b"]].concat();
    for (brought, why) in [
        (lists(&nine, []), "at least 10"),
        (lists(&repeated, []), "Balloon Stand"),
        (lists(&["Balloon Stand"], []), "not an Attraction printing"),
        (lists(&["unf:200z"], []), "not an Attraction printing"),
        (lists(&[], 1..=9), "at least 10"),
        (lists(&[], 40..=49), "sunf:49"),
    ] {
        asked.supplements = vec![Some(brought)];
        let reason = refusal(sessions.start_mode(&asked, &LANDS));
        assert!(reason.contains(why), "{reason}");
        // The menu's own request, which names no installed mode, is refused the same.
        let plain = StartRequest {
            mode: None,
            deck: "dimir-hogaak".to_owned(),
            ..asked.clone()
        };
        assert_eq!(refusal(sessions.start(&plain)), reason);
        assert_eq!(sessions.current().unwrap().session, first);
    }
    // Three opened Attractions were dealt, so these are not the player's to bring.
    let mut asked = request(&LIMITED);
    asked.supplements = vec![Some(lists(&["unf:218b", "unf:218a", "unf:223b"], []))];
    let reason = refusal(sessions.start_mode(&asked, &LIMITED));
    assert!(reason.contains("Information Booth"), "{reason}");
    sessions.close();
}

#[test]
fn the_second_game_of_a_match_brings_what_the_first_did() {
    let dir = tempfile::tempdir().unwrap();
    let open = || Sessions::new(&CARDS, Some(dir.path().to_owned()), |_| {}).on_calling_thread();
    let mut opening = StartGame::from_mode_request(&CARDS, &LIMITED, &request(&LIMITED)).unwrap();
    opening.humans = vec![Seat::P0, Seat::P1];
    opening.agents.clear();
    opening.stops = StopsSetting::SMART;
    opening.decks[1] = vec![(60, SWAMP.to_owned())];
    let sessions = open();
    let (id, first) = sessions.start_match(&opening).unwrap();
    sessions.concede(first).unwrap();
    sessions.close();

    let sessions = open();
    assert_eq!(sessions.resume_latest().session, Some(first));
    let mine = SubmitSideboardRequest {
        match_id: id,
        completed_game: 1,
        main: opening.decks[0].clone(),
        basic_additions: Vec::new(),
    };
    let other = SubmitSideboardRequest {
        main: opening.decks[1].clone(),
        ..mine.clone()
    };
    sessions.submit_sideboard(&mine).unwrap();
    sessions.submit_sideboard_as(Seat::P1, &other).unwrap();
    assert!(sessions.current().unwrap().session > first);
    let replay = sessions.current_replay().unwrap();
    assert_eq!(replay.seed, opening.seed + 1);
    assert_eq!(replay.supplements, opening.supplements);
    sessions.close();
}

#[test]
fn a_save_with_no_supplements_has_no_field_for_them_and_a_bad_one_is_refused() {
    let start = StartGame::from_mode_request(&CARDS, &LANDS, &request(&LANDS)).unwrap();
    let mut file = ReplayFile::dealt(&start);
    let mut saved = serde_json::to_value(&file).unwrap();
    assert_eq!(saved.get("supplements"), None);
    file = serde_json::from_value(saved.clone()).unwrap();
    assert!(file.supplements.is_empty());
    file.setup(&CARDS).unwrap();

    saved["supplements"] = serde_json::json!([{"attractions": [[1, "unf:218a"], [1, "unf:218b"]]}]);
    file = serde_json::from_value(saved).unwrap();
    assert!(matches!(file.setup(&CARDS), Err(SessionError::Deck { .. })));
}

/// A game rebuilt from the board of a turn would have to guess which printing of an Attraction each
/// one was, so the board says that it does not hold them all.
#[test]
fn no_turns_board_claims_to_hold_an_attraction_deck() {
    let mut start = StartGame::from_mode_request(&CARDS, &LIMITED, &request(&LIMITED)).unwrap();
    start.humans.clear();
    start.agents = StartGame::others(2, &[], "random");
    // The sticker sheets of the other seat are a reason of their own.
    start.supplements.truncate(1);
    let mut game = Game::new(&CARDS, &start, SESSION).unwrap();
    let mut boards = Vec::new();
    while boards.len() < 2 {
        game.next_view()
            .expect("the game goes on past its second turn");
        boards = (game.replay().log.iter())
            .filter_map(|entry| match entry {
                Entry::Checkpoint(board) => Some(board.lingering.clone()),
                _ => None,
            })
            .collect();
    }
    for lingering in boards {
        assert_eq!(lingering.as_deref(), Some("an Attraction deck"));
    }
}
