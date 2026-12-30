// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulam Djinn {5}{G}
//! Creature — Djinn, 6/6
//!
//! Trample
//! This creature gets -2/-2 as long as green is the most common color among all permanents or is
//! tied for most common.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SulamDjinn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::MostCommonColor(Colors::GREEN)),
        modifications: &[Modification::ModifyPt(-2, -2)],
    })])
    .card();
