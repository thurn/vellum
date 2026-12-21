// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Savage {2}{G}
//! Creature — Elf, 2/2
//!
//! Whenever a Beast enters, you may draw a card.
// End of the generated card header.
// Phase draft bed57a7ffb75: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WirewoodSavage
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Subtype(Subtype::Beast)),
            )
        },
    )
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
