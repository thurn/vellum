// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Warden {G}
//! Creature — Elf Shaman, 1/1
//!
//! Whenever another creature enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread 614c882e8b11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceWarden
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&gain_life(you(), 1))])
    .card();
