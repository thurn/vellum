// Generated from the card store by `just card header`: notes go below the end marker.
//! Act on Impulse {2}{R}
//! Sorcery
//!
//! Exile the top three cards of your library. Until end of turn, you may play those cards. (If you
//! cast a spell this way, you still pay its costs. You can play a land this way only if you have an
//! available land play remaining.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ActOnImpulse
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 3)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
