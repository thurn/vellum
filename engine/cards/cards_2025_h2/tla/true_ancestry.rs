// Generated from the card store by `just card header`: notes go below the end marker.
//! True Ancestry {1}{G}
//! Sorcery — Lesson
//!
//! Return up to one target permanent card from your graveyard to your hand.
//! Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Phase draft ca24de55685a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::TrueAncestry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            create_tokens(you(), &CLUE, 1),
        ]))])
    .card()
    .creating(&[&CLUE]);
