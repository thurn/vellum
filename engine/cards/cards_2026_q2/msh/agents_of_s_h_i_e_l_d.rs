// Generated from the card store by `just card header`: notes go below the end marker.
//! Agents of S.H.I.E.L.D. {2}{W}
//! Creature — Human Spy Hero, 2/4
//!
//! Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 83d009697a7e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::AgentsOfSHIELD
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
