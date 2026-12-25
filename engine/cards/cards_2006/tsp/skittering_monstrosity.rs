// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Monstrosity {3}{B}{B}
//! Creature — Horror, 5/5
//!
//! When you cast a creature spell, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 6ec2d3f2d2fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitteringMonstrosity
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&sacrifice(this()))])
    .card();
