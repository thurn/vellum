//! A commander whose owner chooses its color before the game begins (see CR 903.4b): who is asked,
//! when, among which colors, and what keeps the choice.

use crate::COMMANDER_FORMAT;
use crate::LAND;
use crate::facade::card::{Ability, CardDef, Colors, Face, Supertypes, Types};
use crate::facade::ids::Seat;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch, State,
    Step, apply, concede, next,
};
use vellum_card::Purpose;

const LEGEND: Face = Face {
    supertypes: Supertypes::LEGENDARY,
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    ..Face::EMPTY
};

/// "If this creature is your commander, choose a color before the game begins. This creature is the
/// chosen color."
static ASKS: CardDef = vellum_card::card(
    "Test Asks",
    &[Face {
        abilities: &[Ability::choose_commander_color()],
        ..LEGEND
    }],
);
static PLAIN: CardDef = vellum_card::card("Test Plain", &[LEGEND]);
static CARDS: CardTable = CardTable::new(&[&LAND, &ASKS, &PLAIN]);

const LIBRARY: &Decklist = &[(98, "Test Land"), (1, "Test Asks")];
const ASKS_LIST: &Decklist = &[(1, "Test Asks")];
const PLAIN_LIST: &Decklist = &[(1, "Test Plain")];

fn table(leaders: &[&Decklist]) -> GameTable {
    let decks = vec![LIBRARY; leaders.len()];
    let identities = vec![Colors::GREEN; leaders.len()];
    GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &decks, leaders, &identities).unwrap()
}

fn deal(t: &GameTable) -> State<Large> {
    State::<Large>::deal(t, 11, Profile::EXACT).unwrap()
}

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

fn answer(t: &GameTable, s: &mut State<Large>, c: Choice) {
    apply(s, t, &mut Scratch::new(), &mut Replay, c);
}

/// Has the first player asked play first, and returns that player and the next question.
fn play_first(t: &GameTable, s: &mut State<Large>) -> (Seat, Decision<Large>) {
    let d = decide(t, s);
    assert_eq!(d.prompt.purpose, Purpose::PlayOrDraw);
    answer(t, s, Choice(0));
    (d.player, decide(t, s))
}

/// The colors `d` offers, as the numbers of [`Colors::EACH`].
fn offered(d: &Decision<Large>) -> Vec<usize> {
    (0..5)
        .filter(|&n| {
            d.candidates
                .options()
                .any(|o| matches!(o, Opt::Number(k) if usize::try_from(k) == Ok(n)))
        })
        .collect()
}

fn commander(s: &State<Large>, player: Seat) -> <Large as crate::facade::Layout>::Slot {
    s.commanders_of(player).sole().expect("one commander")
}

/// Each player whose commander asks chooses in turn order from the starting player, before anyone
/// draws, and the other player isn't asked. The commander is the color, and so is its owner's
/// identity, but a card of the same name in the library is colorless.
#[test]
fn players_choose_in_turn_order_before_the_opening_hands() {
    let t = table(&[ASKS_LIST, PLAIN_LIST, ASKS_LIST]);
    let mut s = deal(&t);
    let (first, mut d) = play_first(&t, &mut s);
    let turns = [Seat::P0, Seat::P1, Seat::P2, Seat::P0, Seat::P1];
    let from = turns.iter().position(|&p| p == first).unwrap();
    let asked: Vec<Seat> = (turns[from..from + 3].iter().copied())
        .filter(|&p| p != Seat::P1)
        .collect();
    for (n, &player) in asked.iter().enumerate() {
        assert_eq!((d.prompt.purpose, d.player), (Purpose::Color, player));
        assert_eq!(offered(&d), [0, 1, 2, 3, 4]);
        assert!(s.zone(ZoneKey::Of(player, Zone::Hand)).is_empty());
        answer(&t, &mut s, Choice(n as u16));
        d = decide(&t, &mut s);
    }
    assert_eq!(d.prompt.purpose, Purpose::Mulligan);
    for (n, &player) in asked.iter().enumerate() {
        let slot = commander(&s, player);
        assert_eq!(s.colors(&t, slot), Colors::EACH[n]);
        assert_eq!(
            s.commander_identity(&t, player),
            Colors::GREEN.union(Colors::EACH[n]).0
        );
        let named = |zone| {
            crate::fixture_slots(s.zone(ZoneKey::Of(player, zone)))
                .find(|&slot| s.definition_name(&t, slot) == ASKS.name)
        };
        let same_name = (named(Zone::Library).or_else(|| named(Zone::Hand)))
            .expect("the card of the same name in the deck");
        assert_eq!(s.colors(&t, same_name), Colors::NONE);
    }
    let other = commander(&s, Seat::P1);
    assert_eq!(s.colors(&t, other), Colors::NONE);
    assert_eq!(s.commander_identity(&t, Seat::P1), Colors::GREEN.0);
    s.check_invariants(&t).unwrap();
}

/// Only the colors that leave the deck legal are offered, and nobody is asked about a single one.
#[test]
fn a_deck_that_needs_one_color_has_it_chosen() {
    let mut t = table(&[ASKS_LIST, ASKS_LIST]);
    t.limit_commander_colors(vec![Colors::BLUE, Colors::WHITE.union(Colors::RED)]);
    let mut s = deal(&t);
    let (_, d) = play_first(&t, &mut s);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Color, Seat::P1));
    assert_eq!(offered(&d), [0, 3]);
    answer(&t, &mut s, Choice(1));
    assert_eq!(decide(&t, &mut s).prompt.purpose, Purpose::Mulligan);
    assert_eq!(s.colors(&t, commander(&s, Seat::P0)), Colors::BLUE);
    assert_eq!(s.colors(&t, commander(&s, Seat::P1)), Colors::RED);
}

/// A player who leaves while asked holds up no one: the next player is asked.
#[test]
fn a_player_who_leaves_while_asked_passes_the_question_on() {
    let t = table(&[ASKS_LIST; 3]);
    let mut s = deal(&t);
    let (_, d) = play_first(&t, &mut s);
    let leaver = d.player;
    concede(&mut s, &t, &mut Scratch::new(), leaver);
    let d = decide(&t, &mut s);
    assert_eq!(d.prompt.purpose, Purpose::Color);
    assert_ne!(d.player, leaver);
    s.check_invariants(&t).unwrap();
}

/// A subgame keeps the choice, since the deck was built with it.
#[test]
fn a_subgame_keeps_the_chosen_color() {
    let t = table(&[ASKS_LIST; 2]);
    let mut s = deal(&t);
    play_first(&t, &mut s);
    answer(&t, &mut s, Choice(2));
    decide(&t, &mut s);
    answer(&t, &mut s, Choice(3));
    let inner = s.deal_subgame(COMMANDER_FORMAT).unwrap();
    for player in [Seat::P0, Seat::P1] {
        let slot = commander(&s, player);
        assert_ne!(s.colors(&t, slot), Colors::NONE);
        assert_eq!(inner.colors(&t, slot), s.colors(&t, slot));
    }
}
