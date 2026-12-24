// Generated from the card store by `just card header`: notes go below the end marker.
//! Windstorm Drake {4}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! Other creatures you control with flying get +1/+0.
// End of the generated card header.
// Provisional (unread ce3402b95f67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindstormDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
