//! Stop at the first decision. The two deck sizes exercise both layouts.
use super::SESSION;
use vellum_cards::CARDS;
use vellum_engine::event::{Event, Sink};
use vellum_engine::state::ZoneKey;
use vellum_engine::{Decision, Large, Layout, Relayout, State, compute_decision};
use vellum_module::{
    Choice, Deck, DeckList, DeckRole, Format, Mode, Msg, Prepare, Seat, Setup, SetupInput,
    SetupPolicy, SetupQuestion, Zone,
};
use vellum_protocol::{MatchLength, SelectedMode, SessionError, StartRequest};
use vellum_session::Game;

const MODE: Mode = Mode::new(
    "opening",
    vellum_module::Msg::screen_multiplayer,
    Format::CONSTRUCTED,
    &[
        Deck {
            key: "short",
            title: "Short",
            lists: &[DeckList {
                role: DeckRole::Library,
                cards: &[(30, "Forest"), (30, "Grizzly Bears")],
            }],
        },
        Deck {
            key: "long",
            title: "Long",
            lists: &[DeckList {
                role: DeckRole::Library,
                cards: &[(60, "Forest"), (60, "Grizzly Bears")],
            }],
        },
    ],
);

fn deal(deck: &str, prepare: Prepare, choice: Choice) -> Result<Game, SessionError> {
    deal_with_policy(deck, prepare, choice, None)
}

fn deal_with_policy(
    deck: &str,
    prepare: Prepare,
    choice: Choice,
    policy: Option<SetupPolicy>,
) -> Result<Game, SessionError> {
    deal_mode(
        deck,
        &Mode {
            prepare: Some(prepare),
            policy,
            ..MODE
        },
        choice,
    )
}

fn deal_mode(deck: &str, mode: &Mode, choice: Choice) -> Result<Game, SessionError> {
    let request = StartRequest {
        match_length: MatchLength::One,
        mode: Some(SelectedMode {
            id: MODE.id.as_str().to_owned(),
            options: [("opening".to_owned(), "choose".to_owned())].into(),
            module: None,
        }),
        format: None,
        opponents: Some(1),
        deck: deck.to_owned(),
        opponent_deck: None,
        agent: "random".to_owned(),
        seed: Some(7),
        fair: false,
        work: None,
        ante: false,
        supplements: Vec::new(),
    };
    Game::from_mode_request(&CARDS, &request, mode, SESSION, &mut |seat, _, options| {
        assert_eq!(seat, Seat::P0);
        assert_eq!(options.len(), 2);
        choice
    })
}

fn opening(_: SetupInput<'_>, setup: &mut dyn Setup) -> Result<(), Msg> {
    let options = [
        Msg::error_cause("Forest"),
        Msg::error_cause("Grizzly Bears"),
    ];
    let pick = setup.choose(Seat::P0, Msg::error_cause("opening card"), &options)?;
    let card = if pick == Choice::at(0) {
        "Forest"
    } else {
        "Grizzly Bears"
    };
    setup.place(Seat::P0, card, Zone::Hand)?;
    setup.shuffle_library(Seat::P0)
}

fn check_hand<L: Layout>(s: &State<L>, game: &Game, size: usize) {
    let slot = s.zone(ZoneKey::Of(Seat::P0, Zone::Hand)).sole().unwrap();
    assert_eq!(s.definition_name(game.table(), slot), "Grizzly Bears");
    assert_eq!(s.library_cards_from_top(Seat::P0).count(), size - 1);
}

// Either seat can win the flip. Compare all candidates before anyone answers.
fn first_decision(game: &Game) -> Decision<Large> {
    if let Some(s) = game.large() {
        compute_decision(s, game.table(), &mut Sink::off()).unwrap()
    } else {
        compute_decision(game.state(), game.table(), &mut Sink::off())
            .unwrap()
            .relayout()
    }
}

#[test]
fn mode_setup_repeats_the_opening_choice_and_shuffle() {
    for deck in ["short", "long"] {
        let start = || deal(deck, opening, Choice::at(1)).unwrap();
        let (a, b) = (start(), start());
        assert_eq!(a.replay().decks, b.replay().decks);
        assert_eq!(a.state_hash(), b.state_hash());
        assert_eq!(a.large().is_some(), deck == "long");
        if let Some(s) = a.large() {
            check_hand(s, &a, 120);
        } else {
            check_hand(a.state(), &a, 60);
        }
        assert!(!a.replay().edited);
        assert_eq!(first_decision(&a), first_decision(&b));
    }
}

#[test]
fn mode_saves_restore_the_deal_and_ordered_setup_without_callbacks() {
    use vellum_module::{AssignedDeck, Assignment};
    use vellum_session::replay::SetupStep;
    let mut mode = Mode {
        prepare: Some(opening),
        assign: Some(|input, _| {
            Ok(input
                .seats
                .iter()
                .map(|s| Assignment {
                    seat: s.seat,
                    deck: AssignedDeck::Offered("short".to_owned()),
                })
                .collect())
        }),
        ..MODE
    };
    let game = deal_mode("long", &mode, Choice::at(1)).unwrap();
    let bytes = game.replay().to_bytes().unwrap();
    // The same request now gets the long deck from the default assignment.
    mode.assign = None;
    let current = deal_mode("long", &mode, Choice::at(0)).unwrap();
    assert_ne!(current.replay().decks, game.replay().decks);
    let file = vellum_session::migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS)
        .unwrap();
    assert_eq!(file.mode_id, "opening");
    assert_eq!(file.modules[0].options["opening"], "choose");
    assert!(matches!(file.setup.as_slice(), [
        SetupStep::Answer { player: 0, index: 1, candidates: 2 },
        SetupStep::Place { player: 0, card, zone },
        SetupStep::Shuffle { player: 0 }
    ] if card == "Grizzly Bears" && Zone::from(*zone) == Zone::Hand));
    let (again, _) = Game::replay_exactly(&CARDS, &file, SESSION).unwrap();
    check_hand(again.state(), &again, 60);
    assert_eq!(again.replay().setup, file.setup);
    assert_eq!(again.replay().mode_id, file.mode_id);
    assert_eq!(again.replay().modules, file.modules);
    assert_eq!(again.replay().decks, file.decks);
    assert!(!again.replay().edited);
    let mut invalid = file;
    invalid.setup[0] = SetupStep::Answer {
        player: 0,
        index: 2,
        candidates: 2,
    };
    assert!(matches!(
        invalid.to_bytes(),
        Err(SessionError::BadReplay { .. })
    ));
    invalid.setup[0] = SetupStep::Shuffle { player: 2 };
    assert!(matches!(
        invalid.to_bytes(),
        Err(SessionError::BadReplay { .. })
    ));
}

#[test]
fn mode_setup_only_rules_entry_emits_an_event() {
    for deck in ["short", "long"] {
        for rules in [false, true] {
            let prepare: Prepare = if rules {
                |_, s| s.enter(Seat::P0, "Grizzly Bears")
            } else {
                |_, s| s.place(Seat::P0, "Grizzly Bears", Zone::Battlefield)
            };
            let mut game = deal(deck, prepare, Choice::at(0)).unwrap();
            assert_eq!(game.large().is_some(), deck == "long");
            let field = ZoneKey::Of(Seat::P0, Zone::Battlefield);
            let count = game.large().map_or_else(
                || game.state().zone(field).count(),
                |s| s.zone(field).count(),
            );
            assert_eq!(count, 1);
            assert!(!game.replay().edited);
            game.next_view().unwrap();
            assert!(game.at_decision());
            let entries = game
                .events()
                .iter()
                .filter(|event| {
                    matches!(
                        event,
                        Event::ZoneChange {
                            from: Zone::Library,
                            to: Zone::Battlefield,
                            ..
                        }
                    )
                })
                .count();
            assert_eq!(entries, usize::from(rules));
        }
    }
}

#[test]
fn mode_setup_rejects_bad_answers_and_missing_cards() {
    for choice in [Choice::at(2), Choice::Number(0)] {
        assert!(matches!(
            deal("short", opening, choice),
            Err(SessionError::Deck { .. })
        ));
    }
    for prepare in [
        (|_: SetupInput<'_>, s: &mut dyn Setup| s.enter(Seat::P0, "Mountain")) as Prepare,
        |_, s| s.shuffle_library(Seat::P5),
        |_, s| {
            s.choose(Seat::P0, Msg::error_cause("empty"), &[])
                .map(|_| ())
        },
    ] {
        assert!(matches!(
            deal("short", prepare, Choice::at(0)),
            Err(SessionError::Deck { .. })
        ));
    }
}

fn computer(input: SetupInput<'_>) -> Seat {
    input.seats.iter().find(|s| !s.human).unwrap().seat
}

fn hidden_hand(input: SetupInput<'_>, setup: &mut dyn Setup) -> Result<(), Msg> {
    opening(input, setup)?;
    let seat = computer(input);
    setup.place(seat, "Forest", Zone::Hand)?;
    let candidates = [Msg::error_cause("keep"), Msg::error_cause("change")];
    let answer = setup.choose(seat, Msg::error_cause("opening"), &candidates)?;
    assert_eq!(answer, Choice::at(0));
    Ok(())
}

#[test]
fn setup_policy_sees_the_same_question_for_different_hidden_cards() {
    fn check<const REMAINING: usize>(q: &SetupQuestion<'_>) -> Choice {
        assert_eq!(
            q,
            &SetupQuestion {
                seat: Seat::try_new(1).unwrap(),
                hand: vec!["Forest"],
                library_size: REMAINING,
                prompt: &Msg::error_cause("opening"),
                candidates: &[Msg::error_cause("keep"), Msg::error_cause("change")],
            }
        );
        Choice::at(2)
    }
    for (deck, policy) in [
        ("short", check::<59> as SetupPolicy),
        ("long", check::<119>),
    ] {
        for hidden in [Choice::at(0), Choice::at(1)] {
            deal_with_policy(deck, hidden_hand, hidden, Some(policy)).unwrap();
            deal(deck, hidden_hand, hidden).unwrap();
        }
    }
}

#[test]
fn setup_policy_checks_computer_answers() {
    fn ask(input: SetupInput<'_>, setup: &mut dyn Setup) -> Result<(), Msg> {
        let seat = computer(input);
        let prompt = Msg::error_cause("pick");
        let options = [Msg::error_cause("first"), Msg::error_cause("second")];
        assert_eq!(setup.choose(seat, prompt.clone(), &options)?, Choice::at(1));
        assert_eq!(
            setup.choose(seat, prompt.clone(), &options[..1])?,
            Choice::at(0)
        );
        assert!(setup.choose(seat, prompt, &[]).is_err());
        Ok(())
    }
    deal_with_policy(
        "short",
        ask,
        Choice::at(0),
        Some(|q| match q.candidates.len() {
            2 => Choice::at(1),
            1 => Choice::Number(0),
            _ => panic!("empty question reached policy"),
        }),
    )
    .unwrap();
}
