//! Cleave and overload, the two casting options that change a spell's text
//! (`CastingOption::Rewritten`), each on a test-only card. Cleave ([CR 702.148a]): "“Cleave
//! [cost]” means “You may cast this spell by paying [cost] rather than paying its mana cost”
//! and “If this spell’s cleave cost was paid, change its text by removing all text found within
//! square brackets in the spell’s rules text.”"
//!
//! [CR 702.148a]: https://yawgatog.com/resources/magic-rules/#R702148a

use vellum_card::effect::build::{creature, destroy, permanents, target};
use vellum_card::prelude::mana_value_at_most;
use vellum_card::{CastingKind, RuleChange};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, Players, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "Cleave {1}. Destroy all creatures [with mana value 2 or less]." for {1}, as Path of Peril.
static CLEAVER: CardDef = vellum_card::card(
    "Test Cleaver",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::cleave(ManaCost::generic(1), 1)],
        abilities: &[
            Ability::spell().effect(&destroy(permanents(Filter::All(&[
                creature(),
                mana_value_at_most(2),
            ])))),
            Ability::spell().effect(&destroy(permanents(creature()))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Destroy target creature. Overload {1}" for {1}, as Damn.
static OVERLOADER: CardDef = vellum_card::card(
    "Test Overloader",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::overload(ManaCost::generic(1), 1)],
        abilities: &[
            Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
            Ability::spell().effect(&destroy(permanents(creature()))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 2/2 creature of mana value 1, and a 4/4 of mana value 4.
static SMALL: CardDef = vellum_card::card(
    "Test Small",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static LARGE: CardDef = vellum_card::card(
    "Test Large",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(4),
        power: Some(4),
        toughness: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You may cast spells from your hand without paying their mana costs."
static FROM_HAND: RuleChange =
    RuleChange::cast_without_paying(Players::You, Filter::Any, Some(Zone::Hand));
static OMNI: CardDef = vellum_card::card(
    "Test Cleave Omni",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&FROM_HAND)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &CLEAVER, &OVERLOADER, &SMALL, &LARGE, &OMNI]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Cleaver"),
    (2, "Test Overloader"),
    (4, "Test Small"),
    (4, "Test Large"),
    (1, "Test Cleave Omni"),
];

/// The first option the face lists, its cleave or overload.
const REWRITTEN: Castings = Castings::only(0);

/// A cast of `slot` with the options `costs` of its face.
const fn with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// A game where P0 has one land, and P1 a creature of each size.
fn game() -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let small = g.give(g.them, SMALL.name, Zone::Battlefield);
    let large = g.give(g.them, LARGE.name, Zone::Battlefield);
    (g, small, large)
}

/// Casts `slot` with `costs`, answering each decision of the cast with its first candidate,
/// and resolves it.
fn cast_and_resolve(g: &mut Game, slot: Slot, costs: Castings) {
    g.pick(with(slot, costs));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
}

#[test]
fn cleaved_the_spell_destroys_every_creature() {
    let (mut g, small, large) = game();
    let spell = g.give(g.me, CLEAVER.name, Zone::Hand);
    cast_and_resolve(&mut g, spell, REWRITTEN);
    assert_eq!(g.s.object(small).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(large).zone(), Zone::Graveyard);
}

#[test]
fn for_its_mana_cost_the_spell_keeps_its_bracketed_words() {
    let (mut g, small, large) = game();
    let spell = g.give(g.me, CLEAVER.name, Zone::Hand);
    cast_and_resolve(&mut g, spell, Castings::NONE);
    assert_eq!(g.s.object(small).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(large).zone(), Zone::Battlefield);
}

#[test]
fn cleave_is_not_paid_with_another_alternative_cost() {
    // A cleave cost is an alternative cost, so a spell cast without paying its mana cost can't
    // also be cast for its cleave cost (CR 118.9a).
    let (mut g, _, _) = game();
    g.give(g.me, OMNI.name, Zone::Battlefield);
    let spell = g.give(g.me, CLEAVER.name, Zone::Hand);
    let d = g.current();
    assert!(index_of(&d, with(spell, Castings::FREE)).is_some());
    assert!(index_of(&d, with(spell, REWRITTEN)).is_some());
    assert!(index_of(&d, with(spell, REWRITTEN.with_free())).is_none());
}

#[test]
fn overloaded_the_spell_targets_nothing_and_destroys_every_creature() {
    let (mut g, small, large) = game();
    let spell = g.give(g.me, OVERLOADER.name, Zone::Hand);
    g.pick(with(spell, REWRITTEN));
    assert_eq!(
        g.current().kind,
        DecisionKind::Priority,
        "no target is asked"
    );
    g.pass_both();
    assert_eq!(g.s.object(small).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(large).zone(), Zone::Graveyard);
}

#[test]
fn overload_is_remembered_and_cleave_is_not() {
    // "If it was overloaded" can be asked; nothing asks whether a cleave cost was paid.
    assert_eq!(
        OVERLOADER.faces[0].casting[0].kind(),
        Some(CastingKind::Overload)
    );
    assert_eq!(CLEAVER.faces[0].casting[0].kind(), None);
}
