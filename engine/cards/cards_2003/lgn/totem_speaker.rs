// Generated from the card store by `just card header`: notes go below the end marker.
//! Totem Speaker {4}{G}
//! Creature — Elf Druid, 3/3
//!
//! Whenever a Beast enters, you may gain 3 life.
// End of the generated card header.
// Provisional (unread b5ad787486b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TotemSpeaker
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Subtype(Subtype::Beast)),
            )
        },
    )
    .effect(&may(you(), &gain_life(you(), 3)))])
    .card();
