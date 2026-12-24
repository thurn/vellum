// Generated from the card store by `just card header`: notes go below the end marker.
//! Silicate Surveyor {4}{R}
//! Creature — Tholian Scout, 4/4
//!
//! Reach
//! When this creature enters, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.
// Provisional (unread e4a838fdce73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilicateSurveyor
    .keywords(Keywords::REACH)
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
