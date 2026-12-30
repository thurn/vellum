// Generated from the card store by `just card header`: notes go below the end marker.
//! Reinterpret {2}{U}{R}
//! Instant
//!
//! Counter target spell. You may cast a spell with equal or lesser mana value from your hand
//! without paying its mana cost.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reinterpret
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            may_cast_free(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    mana_value_at_most_amount(&Amount::ManaValue(target())),
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
