// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Outrage {2}{R}{R}
//! Instant
//!
//! Chandra's Outrage deals 4 damage to target creature and 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 829e9d600047, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasOutrage
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
