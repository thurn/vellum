// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Giant {2}{R}{R}
//! Creature — Giant Warrior, 4/4
//!
//! Whenever this creature attacks, flip two coins. If both coins come up heads, this creature gains
//! double strike until end of turn. If both coins come up tails, this creature gains menace until
//! end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwoHeadedGiant
    .abilities(&[whenever_attacks(&Effect::flip_pair(
        &modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ),
        &modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
