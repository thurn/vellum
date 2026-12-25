// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Strike {2}{R}
//! Instant
//!
//! Seismic Strike deals damage to target creature equal to the number of Mountains you control.
// End of the generated card header.
// Provisional (unread 9a36a288361b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicStrike
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
