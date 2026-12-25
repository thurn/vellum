// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurl into History {3}{U}{U}
//! Instant
//!
//! Counter target artifact or creature spell. Discover X, where X is that spell's mana value.
//! (Exile cards from the top of your library until you exile a nonland card with that mana value or
//! less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom
//! in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// X is the countered spell's mana value.
const DISCOVER: Effect = discover!(Amount::ManaValue(target()));

pub static CARD: CardDef = Printed::HurlIntoHistory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[counter(target()), DISCOVER]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
