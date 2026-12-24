// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk's Packleader {4}{G}
//! Creature — Beast, 4/4
//!
//! Whenever another creature you control with power 3 or greater enters, you may draw a card.
// End of the generated card header.
// Provisional (unread 83a557495b23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(3),
    ])),
);

pub static CARD: CardDef = Printed::GarruksPackleader
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
