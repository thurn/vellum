// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mimeoplasm {2}{B}{G}{U}
//! Legendary Creature — Ooze, 0/0
//!
//! As The Mimeoplasm enters, you may exile two creature cards from graveyards. If you do, it enters
//! as a copy of one of those cards with a number of additional +1/+1 counters on it equal to the
//! power of the other card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMimeoplasm
    .abilities(&[Ability::replacing(&Replacement::copy_one_exile_pair(
        &creature(),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
