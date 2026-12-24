// Generated from the card store by `just card header`: notes go below the end marker.
//! Slickshot Vault-Buster {2}{U}
//! Creature — Human Rogue, 1/4
//!
//! Vigilance
//! This creature gets +2/+0 as long as you've committed a crime this turn. (Targeting opponents,
//! anything they control, and/or cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've committed a crime this turn".
const COMMITTED_A_CRIME: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::SlickshotVaultBuster
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(COMMITTED_A_CRIME),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
