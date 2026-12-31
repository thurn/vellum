//! The session plays the decks a mode assigns to the human and the AI seats.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use vellum_cards::CARDS;
use vellum_engine::{LargeCardIx, Seat};
use vellum_module::{AssignedDeck, Assignment, Deck, DeckList, DeckRole, Mode};
use vellum_protocol::{COMMANDER_FORMAT, StartRequest};
use vellum_session::replay::ReplayFile;
use vellum_session::{Format, GameUpdate, Sessions, StartGame};

const POD: Mode = {
    use vellum_card_names::{decks, names};
    Mode {
        assign: Some(|input, _| {
            let host = input.seats[0].deck.unwrap();
            let mut others = input
                .decks
                .iter()
                .map(|deck| deck.key)
                .filter(|&key| key != host)
                .cycle();
            Ok(input
                .seats
                .iter()
                .map(|choice| Assignment {
                    seat: choice.seat,
                    deck: AssignedDeck::Offered(
                        choice
                            .deck
                            .unwrap_or_else(|| others.next().unwrap())
                            .to_owned(),
                    ),
                })
                .collect())
        }),
        ..Mode::new(
            COMMANDER_FORMAT,
            vellum_module::Msg::screen_commander,
            Format::commander(),
            &[
                Deck {
                    key: "commander-adeline",
                    title: "Adeline",
                    lists: &[
                        DeckList {
                            role: DeckRole::Commander,
                            cards: &[(1, names::ADELINE_RESPLENDENT_CATHAR)],
                        },
                        DeckList {
                            role: DeckRole::Library,
                            cards: decks::COMMANDER_ADELINE,
                        },
                    ],
                },
                Deck {
                    key: "commander-urza",
                    title: "Urza",
                    lists: &[
                        DeckList {
                            role: DeckRole::Commander,
                            cards: &[(1, names::URZA_LORD_HIGH_ARTIFICER)],
                        },
                        DeckList {
                            role: DeckRole::Library,
                            cards: decks::COMMANDER_URZA,
                        },
                    ],
                },
                Deck {
                    key: "commander-reki",
                    title: "Reki",
                    lists: &[
                        DeckList {
                            role: DeckRole::Commander,
                            cards: &[(1, names::REKI_THE_HISTORY_OF_KAMIGAWA)],
                        },
                        DeckList {
                            role: DeckRole::Library,
                            cards: decks::COMMANDER_REKI,
                        },
                    ],
                },
                Deck {
                    key: "commander-griselbrand",
                    title: "Griselbrand",
                    lists: &[
                        DeckList {
                            role: DeckRole::Commander,
                            cards: &[(1, names::GRISELBRAND)],
                        },
                        DeckList {
                            role: DeckRole::Library,
                            cards: decks::COMMANDER_GRISELBRAND,
                        },
                    ],
                },
            ],
        )
    }
};

pub(crate) fn pod(deck: &str, opponents: u8, seed: u32) -> StartGame {
    let mut request = request(deck, opponents);
    request.seed = Some(seed);
    StartGame::from_mode_request(&CARDS, &POD, &request).unwrap()
}

fn request(deck: &str, opponents: u8) -> StartRequest {
    StartRequest {
        mode: None,
        match_length: vellum_protocol::MatchLength::One,
        format: Some(COMMANDER_FORMAT.to_owned()),
        opponents: Some(opponents),
        agent: "greedy".to_owned(),
        seed: Some(7),
        fair: false,
        deck: deck.to_owned(),
        opponent_deck: None,
        work: None,
        ante: false,
        supplements: Vec::new(),
    }
}

fn first_update(updates: &Receiver<GameUpdate>) -> GameUpdate {
    updates
        .recv_timeout(Duration::from_secs(120))
        .expect("the game sends a view")
}

#[test]
fn urza_with_three_opponents_seats_four_players() {
    let (send, updates) = channel();
    let sessions = Sessions::new(&CARDS, None, move |update| {
        let _ = send.send(update);
    });
    sessions
        .start_mode(&request("commander-urza", 3), &POD)
        .expect("a Commander request starts");
    let view = first_update(&updates).view;
    assert_eq!(view.players.sides().count(), 4);
    sessions.close();
}

#[test]
fn the_ai_seats_play_the_other_commander_decks_in_order_and_start_over() {
    let game = pod("commander-urza", 5, 7);
    assert_eq!(game.format, Format::commander());
    assert_eq!(game.seats(), 6);
    let commanders: Vec<&str> = game
        .sideboards
        .iter()
        .map(|list| list[0].1.as_str())
        .collect();
    let named = |key: &str| vellum_card_names::decks::named(key).unwrap().commanders[0];
    // Urza, then Adeline, Reki, Griselbrand, then around again.
    assert_eq!(
        commanders,
        [
            named("commander-urza"),
            named("commander-adeline"),
            named("commander-reki"),
            named("commander-griselbrand"),
            named("commander-adeline"),
            named("commander-reki"),
        ]
    );
}

#[test]
fn a_constructed_deck_is_refused_in_commander_and_a_commander_deck_outside_it() {
    let (send, _updates) = channel();
    let sessions = Sessions::new(&CARDS, None, move |update| {
        let _ = send.send(update);
    });
    assert!(
        sessions
            .start_mode(&request("dimir-hogaak", 3), &POD)
            .is_err()
    );
    assert!(sessions.start(&request("commander-urza", 3)).is_err());
    let mut constructed = request("commander-urza", 1);
    constructed.format = None;
    assert!(sessions.start(&constructed).is_err());
    assert!(
        sessions
            .start_mode(&request("commander-urza", 6), &POD)
            .is_err()
    );
}

/// A seat's list of cards outside its deck holds its commanders and then its companion. The
/// deck has cards of mana value 3 and more, which Lurrus's condition refuses, but that is asked
/// as the game begins, not as the table is built.
#[test]
fn a_seats_list_is_two_commanders_and_then_its_companion() {
    use vellum_card_names::names::{
        GUT_TRUE_SOUL_ZEALOT, LURRUS_OF_THE_DREAM_DEN, RAISED_BY_GIANTS,
    };
    let mut game = pod("commander-urza", 1, 7);
    let pair = [GUT_TRUE_SOUL_ZEALOT, RAISED_BY_GIANTS];
    game.sideboards[0] = (pair.iter().chain(&[LURRUS_OF_THE_DREAM_DEN]))
        .map(|&name| (1, name.to_owned()))
        .collect();
    let (table, _) = ReplayFile::dealt(&game).setup(&CARDS).unwrap();
    let names = |cards: Vec<LargeCardIx>| -> Vec<&str> {
        cards.into_iter().map(|card| table.def(card).name).collect()
    };
    assert_eq!(names(table.commander(Seat::P0).collect()), pair);
    assert_eq!(
        names(table.sideboard(Seat::P0).collect()),
        [LURRUS_OF_THE_DREAM_DEN]
    );
}

#[test]
fn mode_uses_the_commander_roles_even_when_starting_life_differs() {
    use vellum_card_names::names::URZA_LORD_HIGH_ARTIFICER;
    use vellum_module::{FormatRules, StartingLife};
    use vellum_session::perturb::Dealt;

    let format = Format::new(FormatRules {
        starting_life: StartingLife::Each(35),
        ..POD.format.rules()
    });
    let mode = Mode { format, ..POD };
    let start = StartGame::from_mode_request(&CARDS, &mode, &request("commander-urza", 1)).unwrap();
    let (table, dealt) = ReplayFile::dealt(&start).setup(&CARDS).unwrap();
    assert!(matches!(dealt, Dealt::Large(_)));
    assert_eq!(table.format(), format);
    assert_eq!(table.deck_len(Seat::P0), 99);
    let commander = table.commander::<LargeCardIx>(Seat::P0).next().unwrap();
    assert_eq!(table.def(commander).name, URZA_LORD_HIGH_ARTIFICER);
}

/// Clara Oswald's owner may choose any color for her when their deck fits her Doctor's color
/// identity, and only the one the deck needs when it has a card outside it (CR 903.4b).
#[test]
fn the_deck_limits_the_color_chosen_for_a_commander() {
    use vellum_card::Colors;
    use vellum_card_names::names::{CLARA_OSWALD, ISLAND, SWORDS_TO_PLOWSHARES, THE_SIXTH_DOCTOR};
    let choices = |deck: &[(u8, &str)]| {
        let mut game = pod("commander-urza", 1, 7);
        game.decks[0] = deck.iter().map(|&(n, name)| (n, name.to_owned())).collect();
        game.sideboards[0] = [CLARA_OSWALD, THE_SIXTH_DOCTOR]
            .map(|name| (1, name.to_owned()))
            .to_vec();
        let (table, _) = ReplayFile::dealt(&game).setup(&CARDS).unwrap();
        table.commander_color_choices(Seat::P0)
    };
    assert_eq!(choices(&[(98, ISLAND)]), Colors::ALL);
    assert_eq!(
        choices(&[(97, ISLAND), (1, SWORDS_TO_PLOWSHARES)]),
        Colors::WHITE
    );
}

/// Faceless One's owner chooses its color when it leads alone and when it is Wilson's Background,
/// and a deck with red cards outside the pair's other colors offers only red (CR 903.4b).
#[test]
fn the_deck_limits_the_color_chosen_for_a_background() {
    use vellum_card::Colors;
    use vellum_card_names::names::{FACELESS_ONE, MOUNTAIN, WILSON_REFINED_GRIZZLY};
    let alone: &[&str] = &[FACELESS_ONE];
    for leaders in [alone, &[WILSON_REFINED_GRIZZLY, FACELESS_ONE]] {
        let mut game = pod("commander-urza", 1, 7);
        game.decks[0] = vec![(98, MOUNTAIN.to_owned())];
        game.sideboards[0] = leaders.iter().map(|&n| (1, n.to_owned())).collect();
        let (table, _) = ReplayFile::dealt(&game).setup(&CARDS).unwrap();
        let choices = table.commander_color_choices(Seat::P0);
        assert_eq!(choices, Colors::RED, "{leaders:?}");
    }
}
