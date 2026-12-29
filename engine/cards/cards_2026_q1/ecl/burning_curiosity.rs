// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Curiosity {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may blight 1. (You may put a -1/-1 counter on a
//! creature you control.)
//! Exile the top two cards of your library. If this spell's additional cost was paid, exile the top
//! three cards instead. Until the end of your next turn, you may play those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningCuriosity
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::blight(1)],
    }])
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_else(
            Condition::Paid(CastingKind::Additional),
            &exile(top_of_library(&you(), 3)),
            &exile(top_of_library(&you(), 2)),
        ),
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
