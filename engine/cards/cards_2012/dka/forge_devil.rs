// Generated from the card store by `just card header`: notes go below the end marker.
//! Forge Devil {R}
//! Creature — Devil, 1/1
//!
//! When this creature enters, it deals 1 damage to target creature and 1 damage to you.
// End of the generated card header.
// Provisional (unread 61b2aa88c126, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgeDevil
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            deal_damage_to(you(), 1),
        ]))])
    .card();
