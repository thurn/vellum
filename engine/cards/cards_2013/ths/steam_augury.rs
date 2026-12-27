// Generated from the card store by `just card header`: notes go below the end marker.
//! Steam Augury {2}{U}{R}
//! Instant
//!
//! Reveal the top five cards of your library and separate them into two piles. An opponent chooses
//! one of those piles. Put that pile into your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteamAugury
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(5),
        take: Taken::RevealedPiles {
            chooser: &Players::EachOpponent,
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
