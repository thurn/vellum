// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballyrush Banneret {1}{W}
//! Creature — Kithkin Soldier, 2/1
//!
//! Kithkin spells and Soldier spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BallyrushBanneret
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Kithkin),
            Filter::Subtype(Subtype::Soldier),
        ]),
        SpellCost::Less(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
