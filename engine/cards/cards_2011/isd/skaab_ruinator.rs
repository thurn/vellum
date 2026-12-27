// Generated from the card store by `just card header`: notes go below the end marker.
//! Skaab Ruinator {1}{U}{U}
//! Creature — Zombie Horror, 5/6
//!
//! As an additional cost to cast this spell, exile three creature cards from your graveyard.
//! Flying
//! You may cast this card from your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkaabRuinator
    .additional_cost(&[CostPart::exile(3, Zone::Graveyard, creature())])
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cast_self_from(Zone::Graveyard)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
