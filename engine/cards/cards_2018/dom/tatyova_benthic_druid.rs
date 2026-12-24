// Generated from the card store by `just card header`: notes go below the end marker.
//! Tatyova, Benthic Druid {3}{G}{U}
//! Legendary Creature — Merfolk Druid, 3/3
//!
//! Landfall — Whenever a land you control enters, you gain 1 life and draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TatyovaBenthicDruid
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
