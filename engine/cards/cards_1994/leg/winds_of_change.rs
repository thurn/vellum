// Generated from the card store by `just card header`: notes go below the end marker.
//! Winds of Change {R}
//! Sorcery
//!
//! Each player shuffles the cards from their hand into their library, then draws that many cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindsOfChange
    .abilities(&[Ability::spell().effect(&Effect::ForEachPlayer {
        players: Players::EachPlayer,
        starting_with_you: false,
        effect: &with_saved_count(
            &Amount::Count(&hand_of(&Players::ThatPlayer)),
            &sequence(&[
                shuffle_into(Players::ThatPlayer, hand_of(&Players::ThatPlayer)),
                Effect::Draw {
                    player: Players::ThatPlayer,
                    count: Amount::Carried,
                },
            ]),
        ),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
