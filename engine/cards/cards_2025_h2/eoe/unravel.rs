// Generated from the card store by `just card header`: notes go below the end marker.
//! Unravel {1}{U}{U}
//! Instant
//!
//! Counter target spell. If the amount of mana spent to cast that spell was less than its mana
//! value, you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unravel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            if_then(
                Condition::Compare(
                    Amount::Paid(PaidAmount::ManaSpent(target())),
                    Comparison::LessThan,
                    Amount::ManaValue(target()),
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
