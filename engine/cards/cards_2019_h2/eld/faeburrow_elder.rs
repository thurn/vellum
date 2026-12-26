// Generated from the card store by `just card header`: notes go below the end marker.
//! Faeburrow Elder {1}{G}{W}
//! Creature — Treefolk Druid, 0/0
//!
//! Vigilance
//! This creature gets +1/+1 for each color among permanents you control.
//! {T}: For each color among permanents you control, add one mana of that color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each color among permanents you control".
const COLORS: Amount = Amount::Distinct(Quality::Color, &permanents(yours()));

pub static CARD: CardDef = Printed::FaeburrowElder
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(&COLORS, &COLORS, PtSigns::Plus)],
        }),
        Ability::mana_of(Cost::TAP, &Term::EACH_COLOR_AMONG_YOUR_PERMANENTS),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
