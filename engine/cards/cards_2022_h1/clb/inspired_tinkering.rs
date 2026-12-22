// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Tinkering {4}{R}
//! Sorcery
//!
//! Exile the top three cards of your library. Until the end of your next turn, you may play those
//! cards.
//! Create three Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana
//! of any color.")
// End of the generated card header.
// Phase draft b703a86f5613: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::InspiredTinkering
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 3)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
        create_tokens(you(), &TREASURE, 3),
    ]))])
    .card()
    .creating(&[&TREASURE]);
