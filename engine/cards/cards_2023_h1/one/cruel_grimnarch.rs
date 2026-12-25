// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Grimnarch {5}{B}
//! Creature — Phyrexian Cleric, 5/5
//!
//! Deathtouch
//! When this creature enters, each opponent discards a card. For each opponent who can't, you gain
//! 4 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The opponents with no card to discard each give you 4 life.
static DISCARD_THEN_GAIN: Effect = sequence(&[
    discard(each_opponent(), 1),
    for_each_player(Players::Unable, &gain_life(you(), 4)),
]);

pub static CARD: CardDef = Printed::CruelGrimnarch
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&DISCARD_THEN_GAIN)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
