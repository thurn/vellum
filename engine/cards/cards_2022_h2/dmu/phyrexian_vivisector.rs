// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Vivisector {1}{B}
//! Creature — Phyrexian Human, 2/2
//!
//! Whenever a creature you control dies, scry 1. (Look at the top card of your library. You may put
//! that card on the bottom.)
// End of the generated card header.
// Provisional (unread 1ba0bfab67e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PhyrexianVivisector
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1))])
    .card();
