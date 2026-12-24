// Generated from the card store by `just card header`: notes go below the end marker.
//! Snarling Gorehound {B}
//! Creature — Dog, 1/1
//!
//! Menace
//! Whenever another creature you control with power 2 or less enters, surveil 1. (Look at the top
//! card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 7ec527a9c6ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::SnarlingGorehound
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&surveil(you(), 1))])
    .card();
