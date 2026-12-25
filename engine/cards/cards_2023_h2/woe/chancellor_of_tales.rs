// Generated from the card store by `just card header`: notes go below the end marker.
//! Chancellor of Tales {3}{U}
//! Creature — Faerie Advisor, 2/3
//!
//! Flying
//! Whenever you cast an Adventure spell, you may copy it. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChancellorOfTales
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Adventure),
    ))
    .effect(&may(you(), &copy_spell(Objects::TriggeredOn)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
