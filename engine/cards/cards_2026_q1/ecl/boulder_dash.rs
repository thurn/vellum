// Generated from the card store by `just card header`: notes go below the end marker.
//! Boulder Dash {1}{R}
//! Sorcery
//!
//! Boulder Dash deals 2 damage to any target and 1 damage to any other target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BoulderDash
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target().distinct(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(2)),
                (Recipients::target(SpecIx::new(1)), Amount::Fixed(1)),
            ],
        }))])
    .card();
