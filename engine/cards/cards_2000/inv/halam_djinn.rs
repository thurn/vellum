// Generated from the card store by `just card header`: notes go below the end marker.
//! Halam Djinn {5}{R}
//! Creature — Djinn, 6/5
//!
//! Haste
//! This creature gets -2/-2 as long as red is the most common color among all permanents or is tied
//! for most common.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HalamDjinn
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::MostCommonColor(Colors::RED)),
        modifications: &[Modification::ModifyPt(-2, -2)],
    })])
    .card();
