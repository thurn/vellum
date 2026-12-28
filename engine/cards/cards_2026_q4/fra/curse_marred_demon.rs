// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse-Marred Demon {2}{R}{R}
//! Creature — Demon, 4/4
//!
//! Flying, trample
//! When this creature enters, search your library for a card, put it into your hand, shuffle, then
//! discard a card at random.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseMarredDemon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&sequence(&[
        search(you(), Filter::Any, Found::ItToHand),
        discard_at_random(you(), Amount::Fixed(1)),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
