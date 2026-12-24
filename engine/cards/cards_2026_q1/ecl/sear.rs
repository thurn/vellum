// Generated from the card store by `just card header`: notes go below the end marker.
//! Sear {1}{R}
//! Instant
//!
//! Sear deals 4 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 9c4837569304, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
