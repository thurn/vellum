// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride of the Perfect {3}{B}
//! Enchantment
//!
//! Elves you control get +2/+0.
// End of the generated card header.
// Provisional (unread c4d548a79931, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrideOfThePerfect
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Elf),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
