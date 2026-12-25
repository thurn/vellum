// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Horror {2}{B}
//! Creature — Phyrexian Horror, 4/3
//!
//! When you cast a creature spell, sacrifice this creature.
// End of the generated card header.
// Provisional (unread c96071286bd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitteringHorror
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&sacrifice(this()))])
    .card();
