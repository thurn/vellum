// Generated from the card store by `just card header`: notes go below the end marker.
//! Truth or Tale {1}{U}
//! Instant
//!
//! Reveal the top five cards of your library and separate them into two piles. An opponent chooses
//! one of those piles. Put a card from the chosen pile into your hand, then put all other cards
//! revealed this way on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TruthOrTale
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(5),
        take: Taken::OneFromRevealedPileRestBottom {
            chooser: &Players::EachOpponent,
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
