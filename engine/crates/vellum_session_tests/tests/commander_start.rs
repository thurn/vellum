//! A start request for a Commander game: the start screen's `format` and `opponents` seat the
//! human with their deck and one AI seat for each opponent, each playing one of the other
//! Commander decks in the order `DECKS` lists them.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use vellum_cards::CARDS;
use vellum_engine::{LargeCardIx, Seat};
use vellum_protocol::{COMMANDER_FORMAT, DECKS, StartRequest};
use vellum_session::replay::ReplayFile;
use vellum_session::{Format, GameUpdate, Sessions, start_commander};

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
        .start(&request("commander-urza", 3))
        .expect("a Commander request starts");
    let view = first_update(&updates).view;
    assert_eq!(view.players.sides().count(), 4);
    sessions.close();
}

#[test]
fn the_ai_seats_play_the_other_commander_decks_in_order_and_start_over() {
    let game = start_commander("commander-urza", 5, "greedy", 7).unwrap();
    assert_eq!(game.format, Format::COMMANDER);
    assert_eq!(game.seats(), 6);
    let commanders: Vec<&str> = game
        .sideboards
        .iter()
        .map(|list| list[0].1.as_str())
        .collect();
    let keys: Vec<&str> = DECKS
        .iter()
        .filter(|choice| choice.format == Some(COMMANDER_FORMAT))
        .map(|choice| choice.key)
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
    assert_eq!(keys.len(), 4);
}

#[test]
fn a_constructed_deck_is_refused_in_commander_and_a_commander_deck_outside_it() {
    let (send, _updates) = channel();
    let sessions = Sessions::new(&CARDS, None, move |update| {
        let _ = send.send(update);
    });
    assert!(sessions.start(&request("dimir-hogaak", 3)).is_err());
    let mut constructed = request("commander-urza", 1);
    constructed.format = None;
    assert!(sessions.start(&constructed).is_err());
    assert!(start_commander("commander-urza", 6, "greedy", 7).is_err());
}

/// A seat's list of cards outside its deck holds its commanders and then its companion. The
/// deck has cards of mana value 3 and more, which Lurrus's condition refuses, but that is asked
/// as the game begins, not as the table is built.
#[test]
fn a_seats_list_is_two_commanders_and_then_its_companion() {
    use vellum_card_names::names::{
        GUT_TRUE_SOUL_ZEALOT, LURRUS_OF_THE_DREAM_DEN, RAISED_BY_GIANTS,
    };
    let mut game = start_commander("commander-urza", 1, "greedy", 7).unwrap();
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
    use vellum_card_names::{decks::COMMANDER_URZA, names::URZA_LORD_HIGH_ARTIFICER};
    use vellum_module::{Deck, DeckList, DeckRole, FormatRules, Mode};
    use vellum_session::{StartGame, perturb::Dealt};

    let format = Format::new(FormatRules {
        starting_life: 35,
        ..Format::COMMANDER.rules()
    });
    let mode = Mode::new(
        COMMANDER_FORMAT,
        format,
        &[Deck {
            key: "commander-urza",
            lists: &[
                DeckList {
                    role: DeckRole::Commander,
                    cards: &[(1, URZA_LORD_HIGH_ARTIFICER)],
                },
                DeckList {
                    role: DeckRole::Library,
                    cards: COMMANDER_URZA,
                },
            ],
        }],
    );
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
        let mut game = start_commander("commander-urza", 1, "greedy", 7).unwrap();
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
