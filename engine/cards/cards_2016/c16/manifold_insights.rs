// Generated from the card store by `just card header`: notes go below the end marker.
//! Manifold Insights {2}{U}
//! Sorcery
//!
//! Reveal the top ten cards of your library. Starting with the next opponent in turn order, each
//! opponent chooses a different nonland card from among them. Put the chosen cards into your hand
//! and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Them": the cards revealed that are still in your library.
const REVEALED: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::ManifoldInsights
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::You, 10)),
        Effect::Choice(ChoiceEffect::DistinctByOpponentsAmong {
            among: REVEALED,
            filter: &nonland(),
        }),
        return_to_hand(those()),
        put_into_library(REVEALED, LibraryPosition::BottomRandom),
    ]))])
    .card();
