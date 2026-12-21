// Generated from the card store by `just card header`: notes go below the end marker.
//! Salivating Gremlins {2}{R}
//! Creature — Gremlin, 2/3
//!
//! Whenever an artifact you control enters, this creature gets +2/+0 and gains trample until end of
//! turn.
// End of the generated card header.
// Phase draft 48b43863d85f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SalivatingGremlins
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
