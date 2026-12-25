// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicked Visitor {1}{B}
//! Creature — Nightmare, 2/2
//!
//! Whenever an enchantment you control is put into a graveyard from the battlefield, each opponent
//! loses 1 life.
// End of the generated card header.
// Provisional (unread 1187662c6bec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WickedVisitor
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1))])
    .card();
