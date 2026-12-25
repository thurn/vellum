// Generated from the card store by `just card header`: notes go below the end marker.
//! First Volley {1}{R}
//! Instant — Arcane
//!
//! First Volley deals 1 damage to target creature and 1 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 39bfbafbb013, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstVolley
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            deal_damage_to(controller_of(target()), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
