// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogwater Lumaret {B}{G}
//! Creature — Spirit Frog, 2/2
//!
//! Whenever this creature or another creature you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread f4413d53b648, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BogwaterLumaret
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
