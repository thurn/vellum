// Generated from the card store by `just card header`: notes go below the end marker.
//! Winnowing {4}{W}{W}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! For each player, you choose a creature that player controls. Then each player sacrifices all
//! other creatures they control that don't share a creature type with the chosen creature they
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Winnowing
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&Effect::Choice(ChoiceEffect::KeepSharingWithChosen))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
