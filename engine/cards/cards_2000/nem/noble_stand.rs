// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Stand {4}{W}
//! Enchantment
//!
//! Whenever a creature you control blocks, you gain 2 life.
// End of the generated card header.
// Provisional (unread 32f785dd17a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Blocks { what: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NobleStand
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 2))])
    .card();
