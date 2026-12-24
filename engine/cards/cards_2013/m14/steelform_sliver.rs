// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelform Sliver {2}{W}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control get +0/+1.
// End of the generated card header.
// Provisional (unread aa741d0cef9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelformSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
