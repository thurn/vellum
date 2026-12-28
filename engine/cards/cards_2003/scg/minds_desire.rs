// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind's Desire {4}{U}{U}
//! Sorcery
//!
//! Shuffle your library. Then exile the top card of your library. Until end of turn, you may play
//! that card without paying its mana cost.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindsDesire
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            shuffle(you()),
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::FREE.played(),
            ),
        ])),
        Ability::storm(),
    ])
    .card();
