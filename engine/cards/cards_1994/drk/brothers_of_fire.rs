// Generated from the card store by `just card header`: notes go below the end marker.
//! Brothers of Fire {1}{R}{R}
//! Creature — Human Shaman, 2/2
//!
//! {1}{R}{R}: This creature deals 1 damage to any target and 1 damage to you.
// End of the generated card header.
// Provisional (unread 8541f95770e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrothersOfFire
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}{R}")))
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            deal_damage_to(you(), 1),
        ]))])
    .card();
