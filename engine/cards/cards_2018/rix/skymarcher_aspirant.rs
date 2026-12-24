// Generated from the card store by `just card header`: notes go below the end marker.
//! Skymarcher Aspirant {W}
//! Creature — Vampire Soldier, 2/1
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! This creature has flying as long as you have the city's blessing.
// End of the generated card header.
// Provisional (unread 79ed8365463e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkymarcherAspirant
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
