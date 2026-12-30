// Generated from the card store by `just card header`: notes go below the end marker.
//! Zanam Djinn {5}{U}
//! Creature — Djinn, 5/6
//!
//! Flying
//! This creature gets -2/-2 as long as blue is the most common color among all permanents or is
//! tied for most common.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZanamDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::MostCommonColor(Colors::BLUE)),
        modifications: &[Modification::ModifyPt(-2, -2)],
    })])
    .card();
