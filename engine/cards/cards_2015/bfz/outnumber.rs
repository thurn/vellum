// Generated from the card store by `just card header`: notes go below the end marker.
//! Outnumber {R}
//! Instant
//!
//! Outnumber deals damage to target creature equal to the number of creatures you control.
// End of the generated card header.
// Provisional (unread 01e04c0e5f87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Outnumber
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
