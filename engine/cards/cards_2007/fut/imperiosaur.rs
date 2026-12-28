// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperiosaur {2}{G}{G}
//! Creature — Dinosaur, 5/5
//!
//! Spend only mana produced by basic lands to cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Imperiosaur
    .abilities(&[Ability::spend_only_mana_from_basic_lands()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
