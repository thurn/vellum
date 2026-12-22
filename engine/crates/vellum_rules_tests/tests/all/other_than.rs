//! "A permanent other than that creature" ([`Filter::OneOf`] under [`Filter::Not`]): a filter
//! that names particular objects of the resolution, which no characteristic tells apart.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{sacrifice_chosen, you};
use vellum_card::{CounterKind, Filter, Objects, SpecIx, TargetSpec};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const TARGET: Objects = Objects::Target(SpecIx::new(0));

/// "Choose target creature. Sacrifice a creature other than that creature", for no mana.
static OFFERING: CardDef = CardDef {
    name: "Test Offering",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::permanent(CREATURE)])
            .effect(&sacrifice_chosen(
                you(),
                Filter::All(&[CREATURE, Filter::Not(&Filter::OneOf(&TARGET))]),
                1,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &OFFERING, &BEAR]);

const DECK: &Decklist = &[(30, "Test Land"), (5, "Test Offering"), (5, "Test Bear")];

#[test]
fn a_filter_tells_the_named_object_from_another_with_the_same_name() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let named = g.give(g.me, "Test Bear", Zone::Battlefield);
    let other = g.give(g.me, "Test Bear", Zone::Battlefield);
    // A counter tells the two apart as targets; two equal creatures are offered as one.
    g.s.board()
        .set_counters(named, CounterKind::PlusOne, 1)
        .unwrap();
    let offering = g.give(g.me, "Test Offering", Zone::Hand);
    g.pick(cast(offering));
    g.pick_object(named);
    // Only one creature can be sacrificed, so the player is asked nothing.
    g.pass_both();
    assert_eq!(g.s.object(named).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(other).zone(), Zone::Graveyard);
}
