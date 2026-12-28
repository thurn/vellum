// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Salvation {6}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flash; convoke (Your creatures can help cast this spell. Each creature you tap while casting
//! this spell pays for {1} or one mana of that creature's color.)
//! Flying
//! When this creature enters, prevent the next 5 damage that would be dealt this turn to any number
//! of targets, divided as you choose.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::AngelOfSalvation
    .keywords(
        Keywords::CONVOKE
            .union(Keywords::FLASH)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target().range(0, 5))
        .effect(&prevent_next_damage_divided(&Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::Fixed(5),
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
