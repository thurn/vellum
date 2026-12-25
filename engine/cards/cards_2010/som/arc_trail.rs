// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Trail {1}{R}
//! Sorcery
//!
//! Arc Trail deals 2 damage to any target and 1 damage to any other target.
// End of the generated card header.
// Provisional (unread 27e1c7146bf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ArcTrail
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target().distinct(),
        ])
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Fixed(1),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
