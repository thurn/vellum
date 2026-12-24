// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldnight Commander {3}{W}
//! Creature — Human Cleric Soldier, 2/2
//!
//! Whenever another creature you control enters, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 918d85550760, rulings, ui): `just set debt` says what is left to settle.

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
