// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Indignation {2}{W}
//! Enchantment
//!
//! Whenever a creature blocks a black or red creature, the blocking creature gets +1/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::RighteousIndignation
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::BecomesBlocked {
            by: Some(&Filter::Types(Types::CREATURE)),
        },
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::RED)]),
        ])),
    ))
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
