// Generated from the card store by `just card header`: notes go below the end marker.
//! North Star {4}
//! Artifact
//!
//! {4}, {T}: For one spell this turn, you may spend mana as though it were mana of any type to pay
//! that spell's mana cost. (Additional costs are still paid normally.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorthStar
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&Effect::ChangeRule {
            rule: &RuleChange::SPEND_ANY_TYPE_FOR_ONE_SPELL,
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
