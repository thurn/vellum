// Generated from the card store by `just card header`: notes go below the end marker.
//! Icecave Crasher {3}{G}
//! Creature — Beast, 4/4
//!
//! Trample
//! Landfall — Whenever a land you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcecaveCrasher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
