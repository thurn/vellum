// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterkin Shaman {1}{U}
//! Creature — Elemental Shaman, 2/1
//!
//! Whenever a creature you control with flying enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 22a4e31a3a8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::WaterkinShaman
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
