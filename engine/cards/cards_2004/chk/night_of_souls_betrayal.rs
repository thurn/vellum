// Generated from the card store by `just card header`: notes go below the end marker.
//! Night of Souls' Betrayal {2}{B}{B}
//! Legendary Enchantment
//!
//! All creatures get -1/-1.
// End of the generated card header.
// Provisional (unread 157f51aa9e43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightOfSoulsBetrayal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
