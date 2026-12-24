// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Impulse {1}{R}
//! Sorcery
//!
//! Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
// End of the generated card header.
// Provisional (unread e5433f609ae1, rulings, ui): `just set debt` says what is left to settle.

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
