// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Mistbinder {G}{U}
//! Creature — Merfolk Shaman, 2/2
//!
//! Other Merfolk you control get +1/+1.
// End of the generated card header.
// Provisional (unread bc4041255dfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkMistbinder
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Merfolk),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
