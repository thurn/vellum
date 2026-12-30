// Generated from the card store by `just card header`: notes go below the end marker.
//! Lidless Gaze {2}{B}{R}
//! Sorcery
//!
//! Exile the top card of each player's library. Until the end of your next turn, you may play those
//! cards, and mana of any type can be spent to cast those spells.
//! Flashback {2}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LidlessGaze
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{B}{R}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&Players::EachPlayer, 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played().any_mana(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
