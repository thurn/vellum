// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocky Rebuke {1}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockyRebuke
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Permanents(nth_target(1)),
            amount: Amount::Power(target()),
        }))])
    .card();
