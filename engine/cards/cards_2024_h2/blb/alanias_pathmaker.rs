// Generated from the card store by `just card header`: notes go below the end marker.
//! Alania's Pathmaker {3}{R}
//! Creature — Otter Wizard, 4/2
//!
//! When this creature enters, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlaniasPathmaker
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
