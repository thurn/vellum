// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossroads Watcher {2}{G}
//! Creature — Kithkin Ranger, 3/3
//!
//! Trample
//! Whenever another creature you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 57026e9eb538: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CrossroadsWatcher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
