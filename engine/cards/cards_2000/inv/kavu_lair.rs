// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Lair {2}{G}
//! Enchantment
//!
//! Whenever a creature with power 4 or greater enters, its controller draws a card.
// End of the generated card header.
// Provisional (unread 5fa790e93893, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::KavuLair
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(controller_of(that_card()), 1))])
    .card();
