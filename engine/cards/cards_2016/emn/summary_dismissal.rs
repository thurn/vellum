// Generated from the card store by `just card header`: notes go below the end marker.
//! Summary Dismissal {2}{U}{U}
//! Instant
//!
//! Exile all other spells and counter all abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummaryDismissal
    .abilities(&[Ability::spell().effect(&Effect::OnStack(
        StackEffect::ExileOtherSpellsAndCounterAbilities,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
