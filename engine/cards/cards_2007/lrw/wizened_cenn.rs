// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizened Cenn {W}{W}
//! Creature — Kithkin Cleric, 2/2
//!
//! Other Kithkin creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread b1c04fd02e70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizenedCenn
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Kithkin),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
