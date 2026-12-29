// Generated from the card store by `just card header`: notes go below the end marker.
//! Vision, Spectral Synthezoid {6}{U}{U}
//! Legendary Artifact Creature — Robot Hero, 2/5
//!
//! Flying
//! Once during each of your turns, you may cast a noncreature or Robot spell from your hand without
//! paying its mana cost.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_OR_ROBOT: Filter = Filter::AnyOf(&[
    Filter::Not(&Filter::Types(Types::CREATURE)),
    Filter::Subtype(Subtype::Robot),
]);

pub static CARD: CardDef = Printed::VisionSpectralSynthezoid
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::rule_change(&RuleChange::cast_free_once_each_turn(
            NONCREATURE_OR_ROBOT,
            ZoneSet::HAND,
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
