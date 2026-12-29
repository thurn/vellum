// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Rollick {3}{B}
//! Instant
//!
//! If you control a commander, you may cast this spell without paying its mana cost.
//! Exile target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_COMMANDER: Condition = exists(&permanents(Filter::All(&[
    Filter::Commander,
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::DeadlyRollick
    .casting(&[CastingOption::Alternative {
        condition: Some(&CONTROL_COMMANDER),
        cost: ManaCost::generic(0),
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
