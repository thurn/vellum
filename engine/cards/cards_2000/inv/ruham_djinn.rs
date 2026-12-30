// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruham Djinn {5}{W}
//! Creature — Djinn, 5/5
//!
//! First strike
//! This creature gets -2/-2 as long as white is the most common color among all permanents or is
//! tied for most common.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuhamDjinn
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::MostCommonColor(Colors::WHITE)),
        modifications: &[Modification::ModifyPt(-2, -2)],
    })])
    .card();
