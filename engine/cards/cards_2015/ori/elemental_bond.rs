// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Bond {2}{G}
//! Enchantment
//!
//! Whenever a creature you control with power 3 or greater enters, draw a card.
// End of the generated card header.
// Phase draft 5ca376fa1c05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
