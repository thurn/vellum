// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Charger {3}{B}
//! Creature — Horse, 3/3
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! This creature gets +2/+2 as long as you have the city's blessing.
// End of the generated card header.
// Provisional (unread ecf4a1450764, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskCharger
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
