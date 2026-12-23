// Generated from the card store by `just card header`: notes go below the end marker.
//! Eumidian Terrabotanist {1}{G}
//! Creature — Insect Druid, 2/3
//!
//! Landfall — Whenever a land you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EumidianTerrabotanist
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&gain_life(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
