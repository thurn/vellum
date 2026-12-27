// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog's Nullifier {2}{U}{B}
//! Creature — Eldrazi Processor, 2/3
//!
//! Devoid (This card has no color.)
//! Flash
//! Flying
//! When this creature enters, you may put two cards your opponents own from exile into their
//! owners' graveyards. If you do, counter target spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlamogsNullifier
    .keywords(
        Keywords::DEVOID
            .union(Keywords::FLASH)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::process(2)])),
            if_then(if_you_do(), &counter(target())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
