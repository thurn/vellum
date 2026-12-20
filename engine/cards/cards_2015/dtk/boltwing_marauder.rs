// Generated from the card store by `just card header`: notes go below the end marker.
//! Boltwing Marauder {3}{B}{R}
//! Creature — Dragon, 5/4
//!
//! Flying
//! Whenever another creature you control enters, target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 23bc91efb928: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BoltwingMarauder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
