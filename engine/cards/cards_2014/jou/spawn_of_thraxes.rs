// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawn of Thraxes {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters, it deals damage to any target equal to the number of Mountains you
//! control.
// End of the generated card header.
// Provisional (unread a343f581e8a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpawnOfThraxes
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
