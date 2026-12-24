// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with Lava {X}{R}{R}
//! Instant
//!
//! Exile the top X cards of your library. Until the end of your next turn, you may play those
//! cards.
// End of the generated card header.
// Provisional (unread 442a30c3793f, rulings, ui): `just set debt` says what is left to settle.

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
