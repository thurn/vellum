// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcades, the Strategist {1}{G}{W}{U}
//! Legendary Creature — Elder Dragon, 3/5
//!
//! Flying, vigilance
//! Whenever a creature you control with defender enters, draw a card.
//! Each creature you control with defender assigns combat damage equal to its toughness rather than
//! its power and can attack as though it didn't have defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DEFENDERS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Keywords(Keywords::DEFENDER),
]);

const DEFENDER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(DEFENDERS),
);

pub static CARD: CardDef = Printed::ArcadesTheStrategist
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&DEFENDER_ENTERS).effect(&draw(you(), 1)),
        Ability::rule_change(&assigns_combat_damage(
            permanents(DEFENDERS),
            Assigns::Toughness,
        )),
        Ability::rule_change(&attack_despite_defender(permanents(DEFENDERS))).in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
