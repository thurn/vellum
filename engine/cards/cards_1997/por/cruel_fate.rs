// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Fate {4}{U}
//! Sorcery
//!
//! Look at the top five cards of target opponent's library. Put one of those cards into that
//! player's graveyard and the rest on top of their library in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Players = target_player();

pub static CARD: CardDef = Printed::CruelFate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), top_of_library(&THEIRS, 5)),
            choose_cards_among(you(), top_of_library(&THEIRS, 5), 1),
            put_into_graveyard(those()),
            // The four that are left of the five are now the top four.
            put_into_library(
                top_of_library(&THEIRS, 4),
                LibraryPosition::TopAnyOrderByController,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
