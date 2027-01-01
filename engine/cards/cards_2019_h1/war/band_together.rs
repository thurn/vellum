// Generated from the card store by `just card header`: notes go below the end marker.
//! Band Together {2}{G}
//! Instant
//!
//! Up to two target creatures you control each deal damage equal to their power to another target
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BandTogether
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()).range(0, 2),
            TargetSpec::permanent(creature()).distinct(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Permanents(nth_target(1)),
            amount: Amount::Power(target()),
        }))])
    .card();
