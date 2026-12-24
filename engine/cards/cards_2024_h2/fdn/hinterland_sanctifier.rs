// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinterland Sanctifier {W}
//! Creature — Rabbit Cleric, 1/2
//!
//! Whenever another creature you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread 1305a1cac9b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HinterlandSanctifier
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
