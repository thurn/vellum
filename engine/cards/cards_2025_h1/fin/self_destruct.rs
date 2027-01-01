// Generated from the card store by `just card header`: notes go below the end marker.
//! Self-Destruct {1}{R}
//! Instant
//!
//! Target creature you control deals X damage to any other target and X damage to itself, where X
//! is its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SelfDestruct
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::any_target().distinct(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: target(),
            parts: &[
                (Recipients::target(SpecIx::new(1)), Amount::Power(target())),
                (Recipients::Permanents(target()), Amount::Power(target())),
            ],
        }))])
    .card();
