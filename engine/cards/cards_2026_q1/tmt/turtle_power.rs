// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtle Power! {2}{G}
//! Enchantment
//!
//! Flash
//! Turtles you control get +2/+2.
// End of the generated card header.
// Provisional (unread 5a55b0d4d439, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurtlePower
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Turtle),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
