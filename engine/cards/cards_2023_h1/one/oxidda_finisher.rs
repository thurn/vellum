// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidda Finisher {5}{R}{R}
//! Creature — Ogre Rebel, 7/5
//!
//! Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
//! Trample
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OxiddaFinisher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::affinity(&RuleChange::costs_less_for_each(
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Whose(&Players::You),
        ]))),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
