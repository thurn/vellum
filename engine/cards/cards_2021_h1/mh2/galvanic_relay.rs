// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Relay {2}{R}
//! Sorcery
//!
//! Exile the top card of your library. During your next turn, you may play that card.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicRelay
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN
                    .played()
                    .from_later_turns()
                    .during_your_turn(),
            ),
        ])),
        Ability::storm(),
    ])
    .card();
