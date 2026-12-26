// Generated from the card store by `just card header`: notes go below the end marker.
//! Costly Plunder {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CostlyPlunder
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
