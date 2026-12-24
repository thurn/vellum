// Generated from the card store by `just card header`: notes go below the end marker.
//! Crucible of Fire {3}{R}
//! Enchantment
//!
//! Dragon creatures you control get +3/+3.
// End of the generated card header.
// Provisional (unread a349490fa601, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrucibleOfFire
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Dragon),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
