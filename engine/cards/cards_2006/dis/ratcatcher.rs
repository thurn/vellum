// Generated from the card store by `just card header`: notes go below the end marker.
//! Ratcatcher {4}{B}{B}
//! Creature — Ogre Rogue, 4/4
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! At the beginning of your upkeep, you may search your library for a Rat card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ratcatcher
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &search(you(), Filter::Subtype(Subtype::Rat), Found::RevealToHand),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
