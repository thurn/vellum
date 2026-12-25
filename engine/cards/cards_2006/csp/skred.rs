// Generated from the card store by `just card header`: notes go below the end marker.
//! Skred {R}
//! Instant
//!
//! Skred deals damage to target creature equal to the number of snow permanents you control.
// End of the generated card header.
// Provisional (unread 9a661e54ef76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skred
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::SNOW),
            ]))),
        })])
    .card();
