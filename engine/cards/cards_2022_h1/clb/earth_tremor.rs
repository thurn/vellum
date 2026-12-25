// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Tremor {3}{R}
//! Instant
//!
//! Earth Tremor deals damage to target creature or planeswalker equal to the number of lands you
//! control.
// End of the generated card header.
// Provisional (unread 34ad10d5b8d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthTremor
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
