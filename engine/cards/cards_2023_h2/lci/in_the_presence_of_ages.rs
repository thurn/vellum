// Generated from the card store by `just card header`: notes go below the end marker.
//! In the Presence of Ages {2}{G}
//! Instant
//!
//! Reveal the top four cards of your library. You may put a creature card and/or a land card from
//! among them into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InThePresenceOfAges
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::ChooseThenRevealed(
            &Choose {
                count: 1,
                up_to: true,
                filter: creature(),
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            &Choose {
                count: 1,
                up_to: true,
                filter: land(),
                to: PutTo::Hand { reveal: false },
                different: None,
            },
        ),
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
