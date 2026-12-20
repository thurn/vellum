// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldnight Commander {3}{W}
//! Creature — Human Cleric Soldier, 2/2
//!
//! Whenever another creature you control enters, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 918d85550760: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GoldnightCommander
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
