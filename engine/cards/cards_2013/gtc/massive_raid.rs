// Generated from the card store by `just card header`: notes go below the end marker.
//! Massive Raid {1}{R}{R}
//! Instant
//!
//! Massive Raid deals damage to any target equal to the number of creatures you control.
// End of the generated card header.
// Provisional (unread 9ebe4bdcd9a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MassiveRaid
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
