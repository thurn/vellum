// Generated from the card store by `just card header`: notes go below the end marker.
//! Diminishing Returns {2}{U}{U}
//! Sorcery
//!
//! Each player shuffles their hand and graveyard into their library. You exile the top ten cards of
//! your library. Then each player draws up to seven cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiminishingReturns
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle_into(
            each_player(),
            Objects::CardsIn {
                players: &each_player(),
                zones: &[Zone::Hand, Zone::Graveyard],
            },
        ),
        exile(top_of_library(&Players::You, 10)),
        draw_up_to(each_player(), 7),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
