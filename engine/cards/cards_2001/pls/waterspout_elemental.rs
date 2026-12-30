// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterspout Elemental {3}{U}{U}
//! Creature — Elemental, 3/4
//!
//! Kicker {U} (You may pay an additional {U} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, return all other creatures to their owners' hands
//! and you skip your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterspoutElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&sequence(&[
            return_to_hand(Objects::Other(&permanents(creature()))),
            Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipTurn(you()))),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
