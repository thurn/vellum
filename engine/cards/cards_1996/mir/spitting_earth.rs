// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Earth {1}{R}
//! Sorcery
//!
//! Spitting Earth deals damage to target creature equal to the number of Mountains you control.
// End of the generated card header.
// Provisional (unread df5615a06b79, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingEarth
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
