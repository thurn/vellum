// Generated from the card store by `just card header`: notes go below the end marker.
//! Primordial Gnawer {4}{B}
//! Creature — Insect Horror, 5/2
//!
//! When this creature dies, discover 3. (Exile cards from the top of your library until you exile a
//! nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your
//! hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(3));

pub static CARD: CardDef = Printed::PrimordialGnawer
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&DISCOVER)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
