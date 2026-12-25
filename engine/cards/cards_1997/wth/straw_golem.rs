// Generated from the card store by `just card header`: notes go below the end marker.
//! Straw Golem {1}
//! Artifact Creature — Golem, 2/3
//!
//! When an opponent casts a creature spell, sacrifice this creature.
// End of the generated card header.
// Provisional (unread afa1b9bce537, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrawGolem
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&sacrifice(this()))])
    .card();
