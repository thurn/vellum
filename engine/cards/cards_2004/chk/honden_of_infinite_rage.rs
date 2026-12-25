// Generated from the card store by `just card header`: notes go below the end marker.
//! Honden of Infinite Rage {2}{R}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your upkeep, Honden of Infinite Rage deals damage to any target equal to the
//! number of Shrines you control.
// End of the generated card header.
// Provisional (unread 9fa6bc2d83c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HondenOfInfiniteRage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .recipient_first()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Shrine),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .card();
