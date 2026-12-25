// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectrum Sentinel {1}
//! Artifact Creature — Soldier, 1/2
//!
//! Protection from multicolored (This creature can't be blocked, targeted, dealt damage, enchanted,
//! or equipped by anything multicolored.)
//! Whenever a nonbasic land an opponent controls enters, you gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::EachOpponent),
        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    ])),
);

pub static CARD: CardDef = Printed::SpectrumSentinel
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
