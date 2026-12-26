// Generated from the card store by `just card header`: notes go below the end marker.
//! Vona's Hunger {2}{B}
//! Instant
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Each opponent sacrifices a creature of their choice. If you have the city's blessing, instead
//! each opponent sacrifices half the creatures they control of their choice, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VonasHunger
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Holds(you(), PlayerDesignation::CitysBlessing),
        &sacrifice_half(
            each_opponent(),
            creature(),
            &Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, creature())),
            true,
        ),
        &sacrifice_chosen(each_opponent(), creature(), 1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
