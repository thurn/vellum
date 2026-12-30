// Generated from the card store by `just card header`: notes go below the end marker.
//! Eliminate the Impossible {1}{U}
//! Instant
//!
//! Investigate. Creatures your opponents control get -2/-0 until end of turn. If any of them are
//! suspected, they're no longer suspected. (To investigate, create a Clue token. It's an artifact
//! with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

const THEIR_CREATURES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::EliminateTheImpossible
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::Investigate {
            player: Players::You,
            token: &CLUE,
            count: 1,
        }),
        modify(
            THEIR_CREATURES,
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ),
        Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Unsuspect(
            those(),
        ))),
    ]))])
    .card()
    .creating(&[&CLUE]);
