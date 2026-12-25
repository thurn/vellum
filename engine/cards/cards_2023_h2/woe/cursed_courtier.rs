// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Courtier {2}{W}
//! Creature — Human Noble, 3/3
//!
//! Lifelink
//! When this creature enters, create a Cursed Role token attached to it. (Enchanted creature is
//! 1/1.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CURSED_ROLE, create_role};

pub static CARD: CardDef = Printed::CursedCourtier
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&Effect::Keyword(&create_role(
        &CURSED_ROLE,
        Objects::TriggeredOn,
    )))])
    .card()
    .creating(&[&CURSED_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
