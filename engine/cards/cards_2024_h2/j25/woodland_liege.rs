// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Liege {2}{G}
//! Creature — Elf Druid Noble, 2/2
//!
//! Whenever a Beast you control enters, draw a card.
// End of the generated card header.
// Provisional (unread 40ec12f6138e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Beast),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WoodlandLiege
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
