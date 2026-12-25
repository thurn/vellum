// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Dragon {6}{R}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! When this creature enters, it deals damage to target creature equal to the number of Mountains
//! you control.
// End of the generated card header.
// Provisional (unread 11692a25e685, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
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
