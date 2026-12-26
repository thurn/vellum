// Generated from the card store by `just card header`: notes go below the end marker.
//! Sizzling Barrage {1}{R}
//! Instant
//!
//! Sizzling Barrage deals 4 damage to target creature that blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SizzlingBarrage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::BlockedThisTurn,
        ])))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
