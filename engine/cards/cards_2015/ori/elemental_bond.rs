// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Bond {2}{G}
//! Enchantment
//!
//! Whenever a creature you control with power 3 or greater enters, draw a card.
// End of the generated card header.
// Provisional (unread 5ca376fa1c05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(3),
    ])),
);

pub static CARD: CardDef = Printed::ElementalBond
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
