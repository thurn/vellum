// Generated from the card store by `just card header`: notes go below the end marker.
//! Gimli, Counter of Kills {3}{R}
//! Legendary Creature — Dwarf Warrior, 4/3
//!
//! Trample
//! Whenever a creature an opponent controls dies, Gimli deals 1 damage to that creature's
//! controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::GimliCounterOfKills
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&deal_damage_to(controller_of(that_card()), 1))
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
