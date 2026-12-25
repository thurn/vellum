// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuberi, Golden Feather {4}{W}
//! Legendary Creature — Griffin, 3/3
//!
//! Flying
//! Other Griffin creatures get +1/+1.
// End of the generated card header.
// Provisional (unread 12bc1f9ab188, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZuberiGoldenFeather
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Griffin),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
