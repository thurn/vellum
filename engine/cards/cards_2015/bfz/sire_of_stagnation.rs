// Generated from the card store by `just card header`: notes go below the end marker.
//! Sire of Stagnation {4}{U}{B}
//! Creature — Eldrazi, 5/7
//!
//! Devoid (This card has no color.)
//! Whenever a land an opponent controls enters, that player exiles the top two cards of their
//! library and you draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::SireOfStagnation
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        exile(top_of_library(&Players::ControllerOf(that_card()), 2)),
        draw(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
