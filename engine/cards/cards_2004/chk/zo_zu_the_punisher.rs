// Generated from the card store by `just card header`: notes go below the end marker.
//! Zo-Zu the Punisher {1}{R}{R}
//! Legendary Creature — Goblin Warrior, 2/2
//!
//! Whenever a land enters, Zo-Zu deals 2 damage to that land's controller.
// End of the generated card header.
// Provisional (unread 404c6af577d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZoZuThePunisher
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&deal_damage_to(controller_of(that_card()), 2))])
    .card();
