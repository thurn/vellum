// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaping the Rewards {W}
//! Instant
//!
//! Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast
//! this spell. If you do, put this card into your hand as it resolves.)
//! You gain 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapingTheRewards
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    }])
    .abilities(&[Ability::spell().effect(&gain_life(you(), 2))])
    .card();
