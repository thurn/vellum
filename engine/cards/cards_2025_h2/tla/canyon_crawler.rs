// Generated from the card store by `just card header`: notes go below the end marker.
//! Canyon Crawler {4}{B}{B}
//! Creature — Spider Beast, 6/6
//!
//! Deathtouch
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::CanyonCrawler
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
