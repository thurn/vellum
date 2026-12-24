// Generated from the card store by `just card header`: notes go below the end marker.
//! Canyon Jerboa {2}{W}
//! Creature — Mouse, 1/2
//!
//! Landfall — Whenever a land you control enters, creatures you control get +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread fa431cfac159, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CanyonJerboa
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
