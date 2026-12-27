// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog's Despoiler {6}
//! Creature — Eldrazi Processor, 5/5
//!
//! As this creature enters, you may put two cards your opponents own from exile into their owners'
//! graveyards. If you do, this creature enters with four +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlamogsDespoiler
    .abilities(&[Ability::replacing(&Replacement::process_as_enters(2, 4))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
