// Generated from the card store by `just card header`: notes go below the end marker.
//! Profane Prayers {2}{B}{B}
//! Sorcery
//!
//! Profane Prayers deals X damage to any target and you gain X life, where X is the number of
//! Clerics on the battlefield.
// End of the generated card header.
// Provisional (unread ed326f52f6f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ProfanePrayers
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Cleric))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Cleric))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
