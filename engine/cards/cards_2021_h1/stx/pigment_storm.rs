// Generated from the card store by `just card header`: notes go below the end marker.
//! Pigment Storm {3}{R}{R}
//! Sorcery
//!
//! Pigment Storm deals 5 damage to target creature. Excess damage is dealt to that creature's
//! controller instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PigmentStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageExcess {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        }))])
    .card();
