//! "You draw cards from the bottom of your library rather than the top."
//! (`Rewrite::DrawFromBottom`), with test-only cards: which card is drawn, whose draws they are,
//! and how it meets a replacement of the draw, an empty library and a shared library.
//!
//! Implements: none. Exercises CR 121.1 and CR 614.1 (draws and their replacement).

use vellum_card::prelude::*;

use super::cast::Game;
use super::{LAND, SHARED_ZONES_FORMAT};
use crate::facade::game::Game as Engine;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zones::drawing;
use crate::facade::{CardTable, Decklist, Profile};

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(abilities)
}

/// The ability itself.
static REVERSER: CardDef = card(
    "Test Reverser",
    &[enchantment(&[Ability::replacing(
        &Replacement::draws_from_bottom(Players::You),
    )])],
);
/// "If you would draw a card, draw two cards instead."
static DOUBLER: CardDef = card(
    "Test Draw Doubler",
    &[enchantment(&[Ability::replacing(&Replacement::draws(
        Players::You,
    ))
    .effect(&draw(you(), 2))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &REVERSER, &DOUBLER]);
const DECK: &Decklist = &[(40, LAND.name), (2, REVERSER.name), (1, DOUBLER.name)];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The library of `player`, bottom card first.
fn from_bottom(g: &Game, player: Seat) -> Vec<Slot> {
    g.s.library(player).to_vec()
}

fn draws(g: &mut Game, player: Seat, count: u8) {
    drawing::draw(
        &mut Engine::new(&mut g.s, &g.t, &mut g.x.events),
        player,
        count,
    )
    .unwrap();
}

fn in_hand(g: &Game, player: Seat, card: Slot) -> bool {
    g.s.zone(ZoneKey::Of(player, Zone::Hand)).contains(card)
}

#[test]
fn only_its_controller_draws_from_the_bottom() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // A second one changes nothing.
    g.give(me, REVERSER.name, Zone::Battlefield);
    g.give(me, REVERSER.name, Zone::Battlefield);
    let (mine, theirs) = (from_bottom(&g, me), from_bottom(&g, them));
    draws(&mut g, me, 2);
    draws(&mut g, them, 1);
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
    assert!(in_hand(&g, me, mine[0]) && in_hand(&g, me, mine[1]));
    assert_eq!(from_bottom(&g, me), mine[2..]);
    assert!(in_hand(&g, them, *theirs.last().unwrap()));
}

/// See CR 614.6: "A modified event occurs instead". The two draws that replace one each take the
/// bottom card, and nobody is asked which of the two abilities applies first.
#[test]
fn the_draws_that_replace_a_draw_come_from_the_bottom_too() {
    let mut g = game();
    let me = g.me;
    g.give(me, REVERSER.name, Zone::Battlefield);
    g.give(me, DOUBLER.name, Zone::Battlefield);
    let mine = from_bottom(&g, me);
    draws(&mut g, me, 1);
    assert_eq!(from_bottom(&g, me), mine[2..]);
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

/// See CR 121.4: "A player who attempts to draw a card from a library with no cards in it loses".
#[test]
fn a_draw_past_the_last_card_is_still_a_draw_from_an_empty_library() {
    let mut g = game();
    let me = g.me;
    g.give(me, REVERSER.name, Zone::Battlefield);
    let cards = u8::try_from(g.s.library(me).len()).unwrap();
    draws(&mut g, me, cards);
    assert!(g.s.library(me).is_empty());
    assert!(!g.s.player(me).drew_from_empty());
    draws(&mut g, me, 1);
    assert!(g.s.player(me).drew_from_empty());
}

/// In a format with one library for both players, it is the bottom card of that library, and it
/// becomes the drawing player's.
#[test]
fn a_shared_library_gives_its_bottom_card() {
    use crate::facade::Scratch;
    use crate::facade::State;
    use crate::facade::replacement::event::{Reason, move_one_by};
    use crate::facade::table::GameTable;

    let deck = [(20, LAND.name), (1, REVERSER.name)];
    let t = GameTable::new(SHARED_ZONES_FORMAT, &CARDS, [&deck, &[]]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    let mut x = Scratch::recording();
    let (p, q) = (Seat::P0, Seat::P1);
    s.board().begin_at(3, p, TurnStep::PrecombatMain);
    let slot = (s.library(p).iter().copied())
        .find(|&slot| s.definition_name(&t, slot) == REVERSER.name)
        .unwrap();
    let to = Zone::Battlefield;
    move_one_by(&mut s, &t, &mut x.events, p, slot, to, Reason::Effect).unwrap();
    let cards = s.library(p).to_vec();
    drawing::draw(&mut Engine::new(&mut s, &t, &mut x.events), p, 1).unwrap();
    drawing::draw(&mut Engine::new(&mut s, &t, &mut x.events), q, 1).unwrap();
    assert!(s.zone(ZoneKey::Of(p, Zone::Hand)).contains(cards[0]));
    let top = *cards.last().unwrap();
    assert!(s.zone(ZoneKey::Of(q, Zone::Hand)).contains(top));
    assert_eq!(s.library(q).len(), cards.len() - 2);
}
