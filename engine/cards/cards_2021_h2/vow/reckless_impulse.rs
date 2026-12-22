// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Impulse {1}{R}
//! Sorcery
//!
//! Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
// End of the generated card header.
// Phase draft e5433f609ae1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessImpulse
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 2)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
