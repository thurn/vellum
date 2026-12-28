// Generated from the card store by `just card header`: notes go below the end marker.
//! Djinn Illuminatus {5}{U/R}{U/R}
//! Creature — Djinn, 3/5
//!
//! ({U/R} can be paid with either {U} or {R}.)
//! Flying
//! Each instant and sorcery spell you cast has replicate. The replicate cost is equal to its mana
//! cost. (When you cast it, copy it for each time you paid its replicate cost. You may choose new
//! targets for the copies.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjinnIlluminatus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spells_have_replicate(
        instant_or_sorcery(),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
