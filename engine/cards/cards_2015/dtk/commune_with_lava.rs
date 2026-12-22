// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with Lava {X}{R}{R}
//! Instant
//!
//! Exile the top X cards of your library. Until the end of your next turn, you may play those
//! cards.
// End of the generated card header.
// Phase draft 442a30c3793f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommuneWithLava
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library_amount(&you(), &Amount::X)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
