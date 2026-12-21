// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok's Reaper {3}{B}
//! Creature — Nightmare, 3/3
//!
//! Whenever an enchantment you control is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Phase draft 19d916f5683f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AshioksReaper
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
