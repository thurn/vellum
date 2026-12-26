// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape to the Wilds {3}{R}{G}
//! Sorcery
//!
//! Exile the top five cards of your library. You may play cards exiled this way until the end of
//! your next turn.
//! You may play an additional land this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeToTheWilds
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 5)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::ExtraLandPlays(1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
