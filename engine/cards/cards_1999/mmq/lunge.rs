// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunge {2}{R}
//! Instant
//!
//! Lunge deals 2 damage to target creature and 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread cef190d5a25a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Lunge
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And])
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
                amount: Amount::Fixed(2),
            },
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(2),
            },
        ]))])
    .card();
