// Generated from the card store by `just card header`: notes go below the end marker.
//! Siren of the Silent Song {1}{U}{B}
//! Creature — Zombie Siren, 2/1
//!
//! Flying
//! Inspired — Whenever this creature becomes untapped, each opponent discards a card, then each
//! opponent mills a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SirenOfTheSilentSong
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&sequence(&[
            discard(each_opponent(), 1),
            mill(each_opponent(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).says_you_at(&[1])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
