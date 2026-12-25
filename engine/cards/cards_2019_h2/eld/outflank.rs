// Generated from the card store by `just card header`: notes go below the end marker.
//! Outflank {W}
//! Instant
//!
//! Outflank deals damage to target attacking or blocking creature equal to the number of creatures
//! you control.
// End of the generated card header.
// Provisional (unread 058e5fcf4263, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Outflank
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
