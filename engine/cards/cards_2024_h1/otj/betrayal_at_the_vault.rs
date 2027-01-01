// Generated from the card store by `just card header`: notes go below the end marker.
//! Betrayal at the Vault {4}{G}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to each of two other target
//! creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BetrayalAtTheVault
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::exactly(2, TargetKind::Permanent, creature()).distinct(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Permanents(nth_target(1)),
            amount: Amount::Power(target()),
        }))])
    .card();
