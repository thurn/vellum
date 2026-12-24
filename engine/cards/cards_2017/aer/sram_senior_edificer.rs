// Generated from the card store by `just card header`: notes go below the end marker.
//! Sram, Senior Edificer {1}{W}
//! Legendary Creature — Dwarf Advisor, 2/2
//!
//! Whenever you cast an Aura, Equipment, or Vehicle spell, draw a card.
// End of the generated card header.
// Provisional (unread b9b5ae76b0d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
            Filter::Subtype(Subtype::Vehicle),
        ])
    },
);

pub static CARD: CardDef = Printed::SramSeniorEdificer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
