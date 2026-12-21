// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Crescendo {1}{R}
//! Instant
//!
//! Target creature gets +3/+1 until end of turn.
//! Exile the top card of your library. Until the end of your next turn, you may play that card.
// End of the generated card header.
// Phase draft 1c16ffc6ea62: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingCrescendo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 1)],
                Duration::EndOfTurn,
            ),
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();
