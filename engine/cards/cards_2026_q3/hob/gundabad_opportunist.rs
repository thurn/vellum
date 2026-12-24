// Generated from the card store by `just card header`: notes go below the end marker.
//! Gundabad Opportunist {3}{R}
//! Creature — Goblin Rogue, 4/2
//!
//! When this creature enters, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.
// Provisional (unread 1009fbe39249, rulings, ui): `just set debt` says what is left to settle.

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
