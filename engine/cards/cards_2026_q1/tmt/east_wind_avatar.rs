// Generated from the card store by `just card header`: notes go below the end marker.
//! East Wind Avatar {3}{W}
//! Creature — Bird Spirit Avatar, 2/4
//!
//! Flying, vigilance
//! Alliance — Whenever another creature you control enters, this creature gets +1/+0 until end of
//! turn.
// End of the generated card header.
// Phase draft b65541bad0e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EastWindAvatar
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
