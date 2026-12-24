// Generated from the card store by `just card header`: notes go below the end marker.
//! Warteye Witch {2}{B}
//! Creature — Goblin Shaman, 3/2
//!
//! Whenever this creature or another creature you control dies, scry 1.
// End of the generated card header.
// Provisional (unread a99577179a71, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WarteyeWitch
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1))])
    .card();
