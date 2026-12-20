// Generated from the card store by `just card header`: notes go below the end marker.
//! Erkenbrand, Lord of Westfold {3}{R}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever Erkenbrand or another Human you control enters, creatures you control get +1/+0 until
//! end of turn.
// End of the generated card header.
// Phase draft c7b99f3f1876: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ErkenbrandLordOfWestfold
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
