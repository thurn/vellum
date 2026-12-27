//! "As long as a library has twenty or fewer cards in it" ([`Amount::Fewest`] of each player's
//! library), read by a static ability whenever any library changes size.

use vellum_card::prelude::{
    Ability, Amount, CardDef, Comparison, Condition, Face, LayerSpec, Modification, Objects,
    Players, Types, card, library_of,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Profile, State};

const LIBRARY_SIZE: Amount = Amount::Count(&library_of(&Players::You));

static SPAWN: CardDef = card(
    "Test Spawn",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(4, 8)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Fewest(Players::EachPlayer, &LIBRARY_SIZE),
                Comparison::AtMost,
                Amount::Fixed(20),
            )),
            modifications: &[Modification::ModifyPt(4, 8)],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SPAWN]);
const DECK: &Decklist = &[(56, LAND.name), (4, SPAWN.name)];

/// Exiles cards from the top of `player`'s library until `left` are left.
fn shrink(g: &mut Game, player: Seat, left: usize) {
    while g.s.library(player).len() > left {
        let top = *g.s.library(player).last().unwrap();
        g.s.move_object(&mut Sink::off(), top, Zone::Exile, Place::Top)
            .unwrap();
    }
}

fn size(g: &mut Game, spawn: Slot) -> (i32, i32) {
    g.current();
    let derived = g.s.derived(spawn);
    (derived.power.into(), derived.toughness.into())
}

/// Runs the state-based actions once.
fn state_based_actions(t: &GameTable, s: &mut State) {
    crate::facade::sba::check(s, t, &mut Sink::off()).unwrap();
}

#[test]
fn the_smallest_library_decides_whoever_has_it() {
    for theirs in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let spawn = g.give(g.me, SPAWN.name, Zone::Battlefield);
        let small = if theirs { g.them } else { g.me };
        assert_eq!(size(&mut g, spawn), (4, 8));
        shrink(&mut g, small, 21);
        assert_eq!(size(&mut g, spawn), (4, 8));
        shrink(&mut g, small, 20);
        assert_eq!(size(&mut g, spawn), (8, 16));
        // Two small libraries give the bonus once.
        let other = if theirs { g.me } else { g.them };
        shrink(&mut g, other, 5);
        assert_eq!(size(&mut g, spawn), (8, 16));
    }
}

/// The bonus ends as soon as the library grows, so damage it survived kills it.
#[test]
fn a_library_that_grows_past_twenty_ends_the_bonus_at_once() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spawn = g.give(g.me, SPAWN.name, Zone::Battlefield);
    let them = g.them;
    shrink(&mut g, them, 21);
    let top = *g.s.library(them).last().unwrap();
    g.s.move_object(&mut Sink::off(), top, Zone::Hand, Place::Top)
        .unwrap();
    assert_eq!(size(&mut g, spawn), (8, 16));
    g.s.board().set_damage(spawn, 10);
    state_based_actions(&g.t, &mut g.s);
    assert_eq!(g.s.object(spawn).zone(), Zone::Battlefield);
    g.s.move_object(&mut Sink::off(), top, Zone::Library, Place::Top)
        .unwrap();
    g.current();
    state_based_actions(&g.t, &mut g.s);
    assert_eq!(g.s.object(spawn).zone(), Zone::Graveyard);
}
