// Generated from the card store by `just card header`: notes go below the end marker.
//! Healer of the Pride {3}{W}
//! Creature — Cat Cleric, 2/3
//!
//! Whenever another creature you control enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread 8e3e3b28da6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HealerOfThePride
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 2))])
    .card();
