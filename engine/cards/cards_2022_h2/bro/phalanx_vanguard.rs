// Generated from the card store by `just card header`: notes go below the end marker.
//! Phalanx Vanguard {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Vigilance
//! Whenever an artifact you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 2b9b4c100d41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PhalanxVanguard
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
