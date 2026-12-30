// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignite the Future {3}{R}
//! Sorcery
//!
//! Exile the top three cards of your library. Until the end of your next turn, you may play those
//! cards. If this spell was cast from a graveyard, you may play cards this way without paying their
//! mana costs.
//! Flashback {7}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAYED: CastTerms = CastTerms::PLAIN.played();

pub static CARD: CardDef = Printed::IgniteTheFuture
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 3)),
        if_else(
            Condition::CastFrom(this(), Zone::Graveyard),
            &permit_play_free_for(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                &PLAYED,
                &Filter::Any,
            ),
            &permit_cast(you(), those(), Duration::EndOfYourNextTurn, PLAYED),
        ),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{R}"),
        parts: &[],
    }])
    .card();
