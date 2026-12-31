//! A mode may replace the picks or build its own lists. Inspect just the start and the
//! first deal, and make sure a failed replacement leaves the previous game available.

use std::sync::mpsc::channel;
use std::time::Duration;

use vellum_card_names::names::{FOREST, ISLAND};
use vellum_cards::CARDS;
use vellum_module::{
    AssignedDeck, Assignment, BuiltList, CardFacts, Deck, DeckList, DeckRole, Format, Mode, Msg,
    Play, Seat, SeatChoice, SetupInput,
};
use vellum_protocol::{SelectedMode, SessionError, StartRequest};
use vellum_session::{ReplayFile, Sessions, StartGame, perturb::Dealt};

use crate::common::english;

const MODE: Mode = Mode::new(
    "lands",
    vellum_module::Msg::screen_multiplayer,
    Format::CONSTRUCTED,
    &[
        Deck {
            key: "blue",
            title: "Blue",
            lists: &[DeckList {
                role: DeckRole::Library,
                cards: &[(60, ISLAND)],
            }],
        },
        Deck {
            key: "green",
            title: "Green",
            lists: &[
                DeckList {
                    role: DeckRole::Library,
                    cards: &[(60, FOREST)],
                },
                DeckList {
                    role: DeckRole::Sideboard,
                    cards: &[(1, ISLAND)],
                },
            ],
        },
    ],
);

fn request() -> StartRequest {
    StartRequest {
        match_length: vellum_protocol::MatchLength::One,
        mode: Some(SelectedMode {
            id: MODE.id.as_str().to_owned(),
            options: [("extra".to_owned(), FOREST.to_owned())].into(),
            module: None,
        }),
        format: None,
        opponents: Some(1),
        deck: "blue".to_owned(),
        opponent_deck: None,
        agent: "greedy".to_owned(),
        seed: Some(7),
        fair: false,
        work: None,
        ante: false,
        supplements: Vec::new(),
    }
}

fn replace_picks(input: SetupInput<'_>, facts: &dyn CardFacts) -> Result<Vec<Assignment>, Msg> {
    assert_eq!(input.decks, MODE.decks);
    assert_eq!(input.seats[0].deck, Some("blue"));
    assert_eq!(input.seats[1].deck, None);
    let [("extra", name)] = input.options else {
        return Err(Msg::error_cause("missing option"));
    };
    assert!(facts.card(name).is_some());
    let size = 100 + u8::try_from(input.seed % 10).unwrap();
    let key = match input.play {
        Play::Solo => "green",
        Play::Room => "blue",
    };
    // Reverse order to ensure that seats are addressed by identity.
    Ok(vec![
        Assignment {
            seat: input.seats[1].seat,
            deck: AssignedDeck::Built(vec![BuiltList {
                role: DeckRole::Library,
                cards: vec![(size, (*name).to_owned())],
            }]),
        },
        Assignment {
            seat: input.seats[0].seat,
            deck: AssignedDeck::Offered(key.to_owned()),
        },
    ])
}

#[test]
fn mode_picks_use_the_seed_options_and_table_kind() {
    let mode = Mode {
        assign: Some(replace_picks),
        ..MODE
    };
    let request = request();
    let solo = || StartGame::from_mode_request(&CARDS, &mode, &request).unwrap();
    let start = solo();
    assert_eq!(start, solo());
    assert_eq!(start.decks[0], [(60, FOREST.to_owned())]);
    assert_eq!(start.sideboards[0], [(1, ISLAND.to_owned())]);
    assert_eq!(start.decks[1], [(107, FOREST.to_owned())]);
    assert_eq!(start.agents, [(Seat::new(1), "greedy".to_owned())]);
    assert!(matches!(
        ReplayFile::dealt(&start).setup(&CARDS).unwrap().1,
        Dealt::Large(_)
    ));

    let seats = [
        SeatChoice {
            seat: Seat::P0,
            human: true,
            deck: Some("blue"),
        },
        SeatChoice {
            seat: Seat::new(1),
            human: true,
            deck: None,
        },
    ];
    let room = |choices: &[SeatChoice<'_>]| {
        StartGame::resolve_mode(
            &CARDS,
            &mode,
            request.mode.as_ref().unwrap(),
            Play::Room,
            choices,
            7,
            "greedy",
        )
    };
    let game = room(&seats).unwrap();
    assert_eq!(game, room(&seats).unwrap());
    assert_eq!(game.decks[0], [(60, ISLAND.to_owned())]);
    assert_eq!(game.decks[1], start.decks[1]);
    assert_eq!(game.humans, [Seat::P0, Seat::new(1)]);
    assert!(game.agents.is_empty());
    assert!(room(&[seats[0], seats[0]]).is_err());
}

const INVALID: Mode = Mode {
    assign: Some(|input, _| {
        let mut first = Assignment {
            seat: Seat::P0,
            deck: AssignedDeck::Offered("blue".into()),
        };
        let second = Assignment {
            seat: Seat::new(1),
            deck: AssignedDeck::Offered("green".into()),
        };
        let library = |cards| {
            AssignedDeck::Built(vec![BuiltList {
                role: DeckRole::Library,
                cards,
            }])
        };
        match input.options[0].1 {
            "unknown" => first.deck = AssignedDeck::Offered("absent".into()),
            "duplicate" => first.seat = second.seat,
            "outside" => first.seat = Seat::new(2),
            "missing" => return Ok(vec![first]),
            "empty" => first.deck = AssignedDeck::Built(vec![]),
            "wrong" => {
                first.deck = AssignedDeck::Built(vec![BuiltList {
                    role: DeckRole::SharedLibrary,
                    cards: vec![(60, ISLAND.into())],
                }]);
            }
            "zero" => first.deck = library(vec![(0, ISLAND.into())]),
            "short" => first.deck = library(vec![(59, ISLAND.into())]),
            "large" => first.deck = library(vec![(255, ISLAND.into()), (2, FOREST.into())]),
            "card" => first.deck = library(vec![(60, "no such card".into())]),
            _ => return Err(Msg::error_cause("assignment refused")),
        }
        Ok(vec![first, second])
    }),
    ..MODE
};

#[test]
fn mode_rejects_invalid_assignments_before_replacing_the_session() {
    let (send, updates) = channel();
    let sessions = Sessions::new(&CARDS, None, move |update| {
        let _ = send.send(update);
    });
    let mut request = request();
    let original = sessions.start_mode(&request, &MODE).unwrap();
    assert_eq!(
        updates
            .recv_timeout(Duration::from_secs(120))
            .unwrap()
            .session,
        original
    );
    let current = || assert_eq!(sessions.current().unwrap().session, original);
    for (case, why) in [
        ("unknown", "absent"),
        ("duplicate", "repeated"),
        ("outside", "unexpected"),
        ("missing", "no assignment"),
        ("empty", "expected a Library"),
        ("wrong", "expected a Library"),
        ("zero", "zero copies"),
        ("short", "too few"),
        ("large", "257"),
        ("refused", "assignment refused"),
    ] {
        request
            .mode
            .as_mut()
            .unwrap()
            .options
            .insert("case".into(), case.into());
        let Err(SessionError::Deck { reason }) = sessions.start_mode(&request, &INVALID) else {
            panic!("{case}")
        };
        assert!(english(&reason).contains(why), "{case}: {reason:?}");
        current();
    }
    request
        .mode
        .as_mut()
        .unwrap()
        .options
        .insert("case".into(), "card".into());
    assert_eq!(
        sessions.start_mode(&request, &INVALID),
        Err(SessionError::UnknownCard {
            name: "no such card".into()
        })
    );
    current();
    request.opponents = Some(u8::MAX);
    assert!(matches!(
        sessions.start_mode(&request, &INVALID),
        Err(SessionError::Deck { .. })
    ));
    current();

    // A caller can also pass a modified start directly. A failed deal must not retire the game.
    let mut bad = sessions.current_replay().unwrap().start().unwrap();
    bad.decks[0][0].1 = "no such card".into();
    assert!(matches!(
        sessions.start_game(&bad, None),
        Err(SessionError::UnknownCard { .. })
    ));
    current();
    sessions.close();
}

#[test]
fn mode_checks_requested_keys_and_validates_the_final_lists() {
    let mode = Mode {
        assign: Some(replace_picks),
        validate: Some(|lists, facts| {
            assert_eq!(lists[0].cards, [(107, FOREST)]);
            assert!(facts.card(FOREST).is_some());
            vec![Msg::error_cause("the built deck is illegal")]
        }),
        ..MODE
    };
    let mut request = request();
    let resolve = |request: &StartRequest| StartGame::from_mode_request(&CARDS, &mode, request);
    assert_eq!(
        resolve(&request),
        Err(SessionError::Deck {
            reason: Msg::error_cause("the built deck is illegal")
        })
    );
    request.deck = "absent".into();
    assert!(
        matches!(resolve(&request), Err(SessionError::Deck {reason}) if english(&reason).contains("absent"))
    );
    request.mode.as_mut().unwrap().id = "unavailable".into();
    assert!(
        matches!(resolve(&request), Err(SessionError::Deck {reason}) if english(&reason).contains("unavailable"))
    );
}
