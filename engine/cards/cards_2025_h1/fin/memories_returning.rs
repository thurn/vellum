// Generated from the card store by `just card header`: notes go below the end marker.
//! Memories Returning {2}{U}{U}
//! Sorcery
//!
//! Reveal the top five cards of your library. Put one of them into your hand. Then choose an
//! opponent. They put one on the bottom of your library. Then you put one into your hand. Then they
//! put one on the bottom of your library. Put the other into your hand.
//! Flashback {7}{U}{U}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoriesReturning
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: Players::You,
        library: None,
        look: Amount::Fixed(5),
        take: Taken::Alternate {
            other: Players::EachOpponent,
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Top,
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{U}{U}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
