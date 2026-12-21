// Generated from the card store by `just card header`: notes go below the end marker.
//! Griffin Protector {3}{W}
//! Creature — Griffin, 2/3
//!
//! Flying
//! Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft bf39b8e8a0ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GriffinProtector
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
