//! Payments where a permanent's own mana ability has a mana price and an outlet then
//! sacrifices it: the price may be paid from the player's other sources, not only from mana
//! already in the pool.

use super::LAND;
use super::outlet_payment::{SAC_CREATURE, UNTAP_CREATURE, check_payment};
use crate::facade::card::{Ability, CardDef, Cost, CostPart, Face, ManaSet, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};

/// A creature with "{2}, {T}: Add one mana of any color."
static PRICED_CREATURE: CardDef = CardDef {
    name: "Outlet Lamplighter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of(vellum_card::mana("{2}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable =
    CardTable::new(&[&LAND, &UNTAP_CREATURE, &PRICED_CREATURE, &SAC_CREATURE]);

/// Two Test Lands (each "{T}: Add {W}"), Outlet Altar ("Sacrifice a creature: Add one mana of
/// any color") and one creature of `creature`, as the payer's board.
fn board(creature: &'static CardDef) -> (super::cast::Game, Slot) {
    let deck = &[
        (37, LAND.name),
        (1, UNTAP_CREATURE.name),
        (1, PRICED_CREATURE.name),
        (1, SAC_CREATURE.name),
    ];
    let mut g = super::cast::Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, SAC_CREATURE.name, Zone::Battlefield);
    let slot = g.give(g.me, creature.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    (g, slot)
}

/// A tapped Outlet Scarecrow ("{2}, {Q}: Add one mana of any color") beside two lands and the
/// Altar pays {U}{U}: the lands pay {2}, the Scarecrow untaps for {U}, and the Altar then
/// sacrifices it for a second {U}. The payability check once paid the Scarecrow's price only
/// from mana already in the pool before the Altar took it, so it said no. Untapped, the
/// Scarecrow cannot pay {Q} and makes no mana of its own.
#[test]
fn a_sacrificed_permanent_pays_its_own_price_from_the_other_sources() {
    let (mut g, scarecrow) = board(&UNTAP_CREATURE);
    g.s.board().set_tapped(scarecrow, true);
    for (cost, expected) in [
        ("{U}", true),
        ("{U}{U}", true),
        ("{W}{W}{U}", true),
        ("{W}{U}{U}", false),
        ("{3}", true),
        ("{4}", false),
    ] {
        check_payment(&g.s, &g.t, g.me, cost, expected);
    }
    g.s.board().set_tapped(scarecrow, false);
    for (cost, expected) in [("{U}", true), ("{U}{U}", false), ("{3}", true)] {
        check_payment(&g.s, &g.t, g.me, cost, expected);
    }
}

/// The same holds for an untapped creature whose mana ability costs {2} and {T}: the lands pay
/// {2}, it taps for {U}, and the Altar sacrifices it for another.
#[test]
fn a_sacrificed_creature_pays_its_tap_ability_price_from_the_other_sources() {
    let (g, _) = board(&PRICED_CREATURE);
    for (cost, expected) in [
        ("{U}{U}", true),
        ("{W}{U}{U}", false),
        ("{3}", true),
        ("{4}", false),
    ] {
        check_payment(&g.s, &g.t, g.me, cost, expected);
    }
}
