// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonesplitter Sliver {3}{R}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures get +2/+0.
// End of the generated card header.
// Provisional (unread c7549970498a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BonesplitterSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
