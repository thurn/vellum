// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Knight {W}{B}
//! Creature — Zombie Knight, 2/2
//!
//! Whenever another creature you control enters, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread bd4948c6e046, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CorpseKnight
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1))])
    .card();
