// Generated from the card store by `just card header`: notes go below the end marker.
//! Makeshift Mauler {3}{U}
//! Creature — Zombie Horror, 4/5
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeshiftMauler
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
