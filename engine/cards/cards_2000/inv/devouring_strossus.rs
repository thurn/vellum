// Generated from the card store by `just card header`: notes go below the end marker.
//! Devouring Strossus {5}{B}{B}{B}
//! Creature — Phyrexian Horror, 9/9
//!
//! Flying, trample
//! At the beginning of your upkeep, sacrifice a creature.
//! Sacrifice a creature: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 4fd7c7f5fbc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevouringStrossus
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
