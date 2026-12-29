// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossover Collaboration {2}{R}
//! Instant
//!
//! Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 2 or more.)
//! Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards. If this spell was cast using teamwork, create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CrossoverCollaboration
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 2)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
        if_then(
            Condition::Paid(CastingKind::Teamwork),
            &create_tokens(you(), &TREASURE, 1),
        ),
    ]))])
    .casting(&[CastingOption::Teamwork(2)])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
