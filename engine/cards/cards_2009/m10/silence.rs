// Generated from the card store by `just card header`: notes go below the end marker.
//! Silence {W}
//! Instant
//!
//! Your opponents can't cast spells this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Silence
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
