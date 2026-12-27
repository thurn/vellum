// Generated from the card store by `just card header`: notes go below the end marker.
//! Candles of Leng {2}
//! Artifact
//!
//! {4}, {T}: Reveal the top card of your library. If it has the same name as a card in your
//! graveyard, put it into your graveyard. Otherwise, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NAMESAKE: Condition = Condition::Is(
    those(),
    Filter::SameNameAs(&Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::You,
        filter: Filter::Any,
    }),
);

pub static CARD: CardDef = Printed::CandlesOfLeng
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(NAMESAKE, &put_into_graveyard(those()), &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
