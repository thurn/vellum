// Generated from the card store by `just card header`: notes go below the end marker.
//! Crushing Pain {1}{R}
//! Instant — Arcane
//!
//! Crushing Pain deals 6 damage to target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (unread 84331a74beb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushingPain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(6),
        })])
    .card();
