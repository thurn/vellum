//! A static ability of attacking creatures ("attacking creatures you control get +1/+0"): it
//! applies to a creature from its declaration as an attacker until it leaves combat
//! ([CR 508.1k]): "Each chosen creature still controlled by the active player becomes an attacking
//! creature. It remains an attacking creature until it's removed from combat or the combat phase
//! ends, whichever comes first."
//!
//! [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k

use vellum_card::effect::build::permanents;
use vellum_card::{Ability, CardDef, Face, LayerSpec, Modification, Players, Types};

use super::LAND;
use super::cast::Game;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};

/// "Attacking creatures you control get +1/+0."
static HORN: CardDef = CardDef {
    name: "Test Horn",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &HORN, &BEAR]);

/// The powers of `bears`, with the layer results brought up to date only if a change marked
/// them stale.
fn powers(g: &mut Game, bears: [Slot; 3]) -> [i64; 3] {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    bears.map(|bear| i64::from(g.s.power(&g.t, bear)))
}

#[test]
fn the_bonus_lasts_while_the_creature_attacks() {
    let mut g = Game::with(
        &CARDS,
        &[(12, LAND.name), (1, HORN.name), (4, BEAR.name)],
        Profile::EXACT,
    );
    g.give(g.me, HORN.name, Zone::Battlefield);
    let first = g.give(g.me, BEAR.name, Zone::Battlefield);
    let second = g.give(g.me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    let bears = [first, second, theirs];
    assert_eq!(powers(&mut g, bears), [2, 2, 2]);
    for bear in bears {
        g.s.declare_attacker(g.s.permanent_at(bear).unwrap(), g.them);
    }
    assert_eq!(powers(&mut g, bears), [3, 3, 2], "only its controller's");
    g.s.remove_from_combat(g.s.permanent_at(first).unwrap());
    assert_eq!(powers(&mut g, bears), [2, 3, 2]);
    g.s.end_combat();
    assert_eq!(powers(&mut g, bears), [2, 2, 2]);
}
