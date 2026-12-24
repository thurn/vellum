// Generated from the card store by `just card header`: notes go below the end marker.
//! Virulent Plague {2}{B}
//! Enchantment
//!
//! Creature tokens get -2/-2.
// End of the generated card header.
// Provisional (unread 49c619ef6beb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirulentPlague
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Token,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-2, -2)],
    })])
    .card();
