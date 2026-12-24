// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Winder {3}{U}
//! Creature — Snake, 2/3
//!
//! Flying
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! This creature gets +1/+1 as long as you have the city's blessing.
// End of the generated card header.
// Provisional (unread 9af7ec187613, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpireWinder
    .keywords(Keywords::ASCEND.union(Keywords::FLYING))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
