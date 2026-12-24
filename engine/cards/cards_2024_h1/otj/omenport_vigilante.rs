// Generated from the card store by `just card header`: notes go below the end marker.
//! Omenport Vigilante {1}{W}
//! Creature — Human Mercenary, 2/2
//!
//! This creature has double strike as long as you've committed a crime this turn. (Targeting
//! opponents, anything they control, and/or cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've committed a crime this turn".
const COMMITTED_A_CRIME: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::OmenportVigilante
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(COMMITTED_A_CRIME),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
