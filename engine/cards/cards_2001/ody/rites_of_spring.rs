// Generated from the card store by `just card header`: notes go below the end marker.
//! Rites of Spring {1}{G}
//! Sorcery
//!
//! Discard any number of cards. Search your library for up to that many basic land cards, reveal
//! them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitesOfSpring
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_up_to(you(), 255),
        Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::ThatMany,
            found: Found::RevealToHand,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
