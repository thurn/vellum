// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Swordsmith {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! Other Soldier creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread 0e5e45b0ebe9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranSwordsmith
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Soldier),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
