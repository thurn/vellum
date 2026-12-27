// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Reckoning {2}{W}{W}
//! Sorcery
//!
//! Each player chooses a creature they control. Destroy the rest.
//! Flashback {5}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineReckoning
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{W}{W}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&keep_by_type_destroy_rest(
        Players::EachPlayer,
        creature(),
        &[Types::CREATURE],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
