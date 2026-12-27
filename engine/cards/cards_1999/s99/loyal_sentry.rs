// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Sentry {W}
//! Creature — Human Soldier, 1/1
//!
//! When this creature blocks a creature, destroy that creature and this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalSentry
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&destroy(Objects::And(&Objects::TriggeredOn, &this()))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
