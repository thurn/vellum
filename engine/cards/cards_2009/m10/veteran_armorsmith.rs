// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Armorsmith {W}{W}
//! Creature — Human Soldier, 2/3
//!
//! Other Soldier creatures you control get +0/+1.
// End of the generated card header.
// Provisional (unread 4b3b35ec2d9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranArmorsmith
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Soldier),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
