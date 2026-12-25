// Generated from the card store by `just card header`: notes go below the end marker.
//! Embrace the Unknown {2}{R}
//! Sorcery
//!
//! Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread c1395cedc15e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbraceTheUnknown
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 2)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .casting(&[CastingOption::Retrace])
    .card();
