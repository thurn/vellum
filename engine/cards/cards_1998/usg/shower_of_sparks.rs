// Generated from the card store by `just card header`: notes go below the end marker.
//! Shower of Sparks {R}
//! Instant
//!
//! Shower of Sparks deals 1 damage to target creature and 1 damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (unread e790212e671e, rulings, ui): `just set debt` says what is left to settle.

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
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(1),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
