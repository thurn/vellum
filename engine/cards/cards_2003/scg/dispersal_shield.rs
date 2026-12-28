// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispersal Shield {1}{U}
//! Instant
//!
//! Counter target spell if its mana value is less than or equal to the greatest mana value among
//! permanents you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DispersalShield
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Is(
                Objects::Target(SpecIx::new(0)),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Greatest(
                        Stat::ManaValue,
                        &permanents(Filter::Whose(&Players::You)),
                    )),
                ),
            ),
            &counter(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
