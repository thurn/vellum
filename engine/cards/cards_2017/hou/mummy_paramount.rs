// Generated from the card store by `just card header`: notes go below the end marker.
//! Mummy Paramount {1}{W}
//! Creature — Zombie, 2/2
//!
//! Whenever another Zombie you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft fe10ecf01cee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MummyParamount
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
