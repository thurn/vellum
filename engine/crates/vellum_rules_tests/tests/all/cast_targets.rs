//! "You can't choose an untapped creature as this spell's target as you cast it" limits only the
//! choice made as the spell is cast ([CR 601.2c]): "The player announces their choice of an
//! appropriate object or player for each target the spell requires." A target that untaps later
//! stays legal, and an effect may give the spell an untapped one.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c

use vellum_card::definition::card;
use vellum_card::effect::build::target;
use vellum_card::{
    Ability, CardDef, Effect, Face, Filter, RuleChange, StackEffect, Subtype, SubtypeWords,
    Subtypes, TargetChange, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};

static AN_UNTAPPED_CREATURE: RuleChange = RuleChange::cant_target_when_casting(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Tapped),
]));

static HOLD: CardDef = card(
    "Test Hold",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        has_mana_cost: true,
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::rule_change(&AN_UNTAPPED_CREATURE).on_the_stack(),
        ],
        ..Face::EMPTY
    }],
);
static RELEASE: CardDef = card(
    "Test Release",
    &[Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target()))],
        ..INSTANT
    }],
);
static REDIRECT: CardDef = card(
    "Test Redirect",
    &[Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell().with_a_single_target())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }))],
        ..INSTANT
    }],
);
const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};
static BEAR: CardDef = card("Test Bear", &[CREATURE]);
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face {
        power: Some(3),
        ..CREATURE
    }],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &HOLD, &RELEASE, &REDIRECT, &BEAR, &OGRE]);
const DECK: &Decklist = &[
    (9, LAND.name),
    (1, HOLD.name),
    (1, RELEASE.name),
    (1, REDIRECT.name),
    (2, BEAR.name),
    (1, OGRE.name),
];

/// A game in which I hold a Test Hold and they control a tapped creature, an untapped one and
/// a tapped one of another name, in that order, so that casting it asks for the target.
fn game() -> (Game, Slot, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let hold = g.give(g.me, HOLD.name, Zone::Hand);
    let bears =
        [BEAR.name, BEAR.name, OGRE.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    set_tapped(&mut g, bears[0], true);
    set_tapped(&mut g, bears[2], true);
    (g, hold, bears)
}

fn set_tapped(g: &mut Game, slot: Slot, tapped: bool) {
    let permanent = g.s.permanent_at(slot).unwrap();
    let _ = g.s.set_tapped(permanent, tapped);
}

/// Casts the Test Hold on the tapped creature.
fn cast_hold(g: &mut Game, hold: Slot, on: Slot) {
    g.pick(cast(hold));
    g.pick_object(on);
}

#[test]
fn only_a_tapped_creature_can_be_chosen() {
    let (mut g, hold, [tapped, untapped, _]) = game();
    g.pick(cast(hold));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    assert!(object_index(&d, tapped).is_some());
    assert_eq!(object_index(&d, untapped), None);
}

#[test]
fn it_cant_be_cast_with_every_creature_untapped() {
    let (mut g, hold, [bear, _, other]) = game();
    set_tapped(&mut g, bear, false);
    set_tapped(&mut g, other, false);
    assert!(!g.offers_cast(hold));
}

/// The rule says nothing of another spell.
#[test]
fn another_spell_may_target_an_untapped_creature() {
    let (mut g, _, [_, untapped, _]) = game();
    let release = g.give(g.me, RELEASE.name, Zone::Hand);
    g.pick(cast(release));
    assert!(object_index(&g.current(), untapped).is_some());
}

#[test]
fn a_target_that_untaps_stays_legal_and_enchanted() {
    let (mut g, hold, [bear, _, _]) = game();
    let release = g.give(g.me, RELEASE.name, Zone::Hand);
    cast_hold(&mut g, hold, bear);
    g.pick(cast(release));
    g.pick_object(bear);
    g.pass_both();
    assert!(!g.s.object(bear).is_tapped());
    g.pass_both();
    assert_eq!(g.s.object(hold).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(hold).attached_to(), Some(bear));
}

#[test]
fn an_effect_may_change_the_target_to_an_untapped_creature() {
    let (mut g, hold, [bear, untapped, _]) = game();
    let redirect = g.give(g.me, REDIRECT.name, Zone::Hand);
    cast_hold(&mut g, hold, bear);
    // The only spell on the stack is chosen without asking.
    g.pick(cast(redirect));
    g.pass_both();
    g.pick(Opt::Object(untapped));
    g.pass_both();
    assert_eq!(g.s.object(hold).attached_to(), Some(untapped));
}
