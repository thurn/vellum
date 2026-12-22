// Generated from the card store by `just card header`: notes go below the end marker.
//! Gundabad Opportunist {3}{R}
//! Creature — Goblin Rogue, 4/2
//!
//! When this creature enters, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.
// Phase draft 1009fbe39249: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GundabadOpportunist
    .abilities(&[when_enters(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
