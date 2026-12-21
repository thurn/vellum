// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Liege {2}{G}
//! Creature — Elf Druid Noble, 2/2
//!
//! Whenever a Beast you control enters, draw a card.
// End of the generated card header.
// Phase draft 40ec12f6138e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
