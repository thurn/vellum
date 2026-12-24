// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Armorer {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Other creatures you control get +0/+1.
// End of the generated card header.
// Provisional (unread 73778aff2f8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranArmorer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
