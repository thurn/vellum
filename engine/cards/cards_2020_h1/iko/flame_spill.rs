// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Spill {2}{R}
//! Instant
//!
//! Flame Spill deals 4 damage to target creature. Excess damage is dealt to that creature's
//! controller instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameSpill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageExcess {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        }))])
    .card();
