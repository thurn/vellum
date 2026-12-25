// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Barrage {4}{R}
//! Sorcery
//!
//! Spire Barrage deals damage to any target equal to the number of Mountains you control.
// End of the generated card header.
// Provisional (unread b6a893f63b3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpireBarrage
    .abilities(&[Ability::spell()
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
