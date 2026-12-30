//! "Choose a land type and a basic land type. Each land of the first chosen type becomes the second
//! chosen type until end of turn."
//!
//! Implements: none. Exercises CR 305.7 and CR 608.2d.

use vellum_card::BasicLandTypes;
use vellum_card::prelude::*;

use crate::cast::{Game, cast};
use crate::facade::{CardTable, Decklist, Opt, Profile, Slot};

static CHARM: CardDef = card(
    "Test Charm",
    &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            choose_value(you(), ChosenKind::LandType),
            choose_value(you(), ChosenKind::BasicLandType),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Chosen(ChosenKind::LandType),
                ])),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
        ]))],
        ..Face::EMPTY
    }],
);

const fn land_face(subtypes: Subtypes) -> Face {
    Face {
        types: Types::LAND,
        subtypes: vellum_card::SubtypeWords::new(subtypes),
        ..Face::EMPTY
    }
}

static ISLAND: CardDef = card(
    "Test Island",
    &[land_face(Subtypes::of(&[Subtype::Island]))],
);
static PLAINS: CardDef = card(
    "Test Plains",
    &[land_face(Subtypes::of(&[Subtype::Plains]))],
);
static SHORE: CardDef = card(
    "Test Shore",
    &[land_face(Subtypes::of(&[Subtype::Island, Subtype::Forest]))],
);

static CARDS: CardTable = CardTable::new(&[&CHARM, &ISLAND, &PLAINS, &SHORE]);
const DECK: &Decklist = &[
    (4, "Test Charm"),
    (12, "Test Island"),
    (12, "Test Plains"),
    (12, "Test Shore"),
];

/// The number of a basic land type in a prompt for a land type of either kind.
fn number_of(subtype: Subtype) -> u8 {
    let place = (BasicLandTypes::SUBTYPES.iter()).position(|&(_, basic)| basic == subtype);
    u8::try_from(place.expect("a basic land type")).unwrap()
}

/// The player casts Test Charm, chooses `from` and then `to`, and it resolves.
fn charm(g: &mut Game, from: Subtype, to: Subtype) {
    let card = g.give(g.me, CHARM.name, Zone::Hand);
    g.pick(cast(card));
    g.pass_both();
    g.pick(Opt::Number(number_of(from)));
    g.pick(Opt::Number(number_of(to)));
    g.main(g.me);
}

fn is(g: &Game, slot: Slot, subtype: Subtype) -> bool {
    g.s.has_subtype(&g.t, slot, subtype)
}

/// The lands of every player change, and lose their other land types. The type chosen second is not
/// what picks the lands, and a second spell sees the types that the first one left.
#[test]
fn the_first_chosen_type_picks_the_lands_that_become_the_second() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let island = g.give(me, ISLAND.name, Zone::Battlefield);
    let plains = g.give(me, PLAINS.name, Zone::Battlefield);
    let shore = g.give(them, SHORE.name, Zone::Battlefield);
    charm(&mut g, Subtype::Island, Subtype::Swamp);
    for land in [island, shore] {
        assert!(is(&g, land, Subtype::Swamp) && !is(&g, land, Subtype::Island));
    }
    assert!(!is(&g, shore, Subtype::Forest));
    assert!(is(&g, plains, Subtype::Plains) && !is(&g, plains, Subtype::Swamp));
    charm(&mut g, Subtype::Island, Subtype::Forest);
    assert!(is(&g, island, Subtype::Swamp) && is(&g, shore, Subtype::Swamp));
    charm(&mut g, Subtype::Swamp, Subtype::Plains);
    for land in [island, shore, plains] {
        assert!(is(&g, land, Subtype::Plains) && !is(&g, land, Subtype::Swamp));
    }
}
