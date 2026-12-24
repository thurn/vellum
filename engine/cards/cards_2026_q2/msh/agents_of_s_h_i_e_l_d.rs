// Generated from the card store by `just card header`: notes go below the end marker.
//! Agents of S.H.I.E.L.D. {2}{W}
//! Creature — Human Spy Hero, 2/4
//!
//! Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 83d009697a7e, rulings, ui): `just set debt` says what is left to settle.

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
