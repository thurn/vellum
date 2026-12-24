// Generated from the card store by `just card header`: notes go below the end marker.
//! Geyserfield Stalker {4}{B}
//! Creature — Elemental, 3/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft fa19294261ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GeyserfieldStalker
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
