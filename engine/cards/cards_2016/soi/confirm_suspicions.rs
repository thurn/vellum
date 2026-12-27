// Generated from the card store by `just card header`: notes go below the end marker.
//! Confirm Suspicions {3}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Investigate three times. (To investigate, create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConfirmSuspicions
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            Effect::Keyword(&vellum_card::KeywordEffect::Investigate {
                player: Players::You,
                count: 3,
                token: &crate::tokens::CLUE,
            }),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
