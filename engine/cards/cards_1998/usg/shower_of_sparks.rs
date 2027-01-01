// Generated from the card store by `just card header`: notes go below the end marker.
//! Shower of Sparks {R}
//! Instant
//!
//! Shower of Sparks deals 1 damage to target creature and 1 damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ShowerOfSparks
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Permanents(target()), Amount::Fixed(1)),
                (Recipients::target(SpecIx::new(1)), Amount::Fixed(1)),
            ],
        }))])
    .card();
