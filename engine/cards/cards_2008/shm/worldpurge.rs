// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldpurge {4}{W/U}{W/U}{W/U}{W/U}
//! Sorcery
//!
//! Return all permanents to their owners' hands. Each player chooses up to seven cards in their
//! hand, then shuffles the rest into their library. Each player loses all unspent mana.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Worldpurge
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(permanents(Filter::Any)),
        Effect::Keyword(&keep_in_hand_shuffle_rest(each_player(), 7)),
        Effect::Keyword(&lose_unspent_mana(each_player())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
