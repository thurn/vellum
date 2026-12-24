// Generated from the card store by `just card header`: notes go below the end marker.
//! Slick Sequence {U}{R}
//! Instant
//!
//! Slick Sequence deals 2 damage to any target. If you've cast another spell this turn, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlickSequence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            if_then(
                Condition::Compare(
                    Amount::OTHER_SPELLS_CAST,
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
