// Generated from the card store by `just card header`: notes go below the end marker.
//! Sauron's Ransom {1}{U}{B}
//! Instant
//!
//! Choose an opponent. They look at the top four cards of your library and separate them into a
//! face-down pile and a face-up pile. Put one pile into your hand and the other into your
//! graveyard. The Ring tempts you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SauronsRansom
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::SeparatedBy {
                separator: &Players::EachOpponent,
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
        ring_tempts(you()),
    ]))])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
