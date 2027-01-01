// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinpoint Avalanche {3}{R}{R}
//! Instant
//!
//! Pinpoint Avalanche deals 4 damage to target creature. The damage can't be prevented.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PinpointAvalanche
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(
            DamageInstruction::DealDamageUnpreventable {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
        ))])
    .card();
