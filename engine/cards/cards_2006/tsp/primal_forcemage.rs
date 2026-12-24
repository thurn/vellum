// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Forcemage {2}{G}
//! Creature — Elf Shaman, 2/2
//!
//! Whenever another creature you control enters, that creature gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft 3d10beea2e12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PrimalForcemage
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
