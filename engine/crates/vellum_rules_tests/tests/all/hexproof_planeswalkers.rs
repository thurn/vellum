//! "Hexproof from planeswalkers" (CR 702.11d), which refuses only what an opponent's
//! planeswalker is the source of.

use vellum_card::effect::build::{destroy, target};
use vellum_card::{
    Ability, CardDef, Cost, Face, Keywords, ObjectAbility, TargetKind, TargetSpec, Types,
};

use super::LAND;
use super::cast::Game;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, Opt, Profile};

const ANY_CREATURE: &[TargetSpec] = &[TargetSpec::one(
    TargetKind::Permanent,
    Filter::Types(Types::CREATURE),
)];

static WARDED_FROM_WALKERS: CardDef = CardDef {
    name: "Test Walker Warded",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::HEXPROOF_FROM_PLANESWALKERS,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static WALKER: CardDef = CardDef {
    name: "Test Destroying Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        abilities: &[Ability::loyalty(1)
            .targeting(ANY_CREATURE)
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ASSASSIN: CardDef = CardDef {
    name: "Test Destroying Creature",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::NONE)
            .targeting(ANY_CREATURE)
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &WARDED_FROM_WALKERS, &WALKER, &ASSASSIN]);

/// The objects the ability of `source` may target.
fn targets_of(g: &mut Game, source: Slot) -> Vec<Slot> {
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.object(Choice::at(i)))
        .collect()
}

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (16, LAND.name),
            (2, WARDED_FROM_WALKERS.name),
            (1, WALKER.name),
            (1, ASSASSIN.name),
        ],
        Profile::EXACT,
    )
}

#[test]
fn an_opponents_planeswalker_cannot_target_hexproof_from_planeswalkers() {
    let mut g = game();
    assert!(g.t.can(Capability::Hexproof));
    let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
    g.give(g.me, ASSASSIN.name, Zone::Battlefield);
    let mine = g.give(g.me, WARDED_FROM_WALKERS.name, Zone::Battlefield);
    let theirs = g.give(g.them, WARDED_FROM_WALKERS.name, Zone::Battlefield);
    let offered = targets_of(&mut g, walker);
    assert!(offered.contains(&mine), "its controller can target it");
    assert!(!offered.contains(&theirs));
}

#[test]
fn an_opponents_creature_can_target_hexproof_from_planeswalkers() {
    let mut g = game();
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
    let theirs = g.give(g.them, WARDED_FROM_WALKERS.name, Zone::Battlefield);
    assert!(targets_of(&mut g, assassin).contains(&theirs));
}
