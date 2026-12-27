// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Resolve {2}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature or land.
//! Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessResolve
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::CREATURE.union(Types::LAND),
    ))])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
