// Generated from the card store by `just card header`: notes go below the end marker.
//! Battering Wurm {6}{G}
//! Creature — Wurm, 4/3
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Creatures with power less than this creature's power can't block it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteringWurm
    .abilities(&[
        Ability::bloodthirst(1),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::stat(
                Stat::Power,
                Comparison::LessThan,
                StatValue::SourcePower,
            )),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
