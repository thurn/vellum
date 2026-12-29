// Generated from the card store by `just card header`: notes go below the end marker.
//! Gamble {R}
//! Sorcery
//!
//! Search your library for a card, put that card into your hand, discard a card at random, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gamble
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::KeepWithoutShuffle),
        return_to_hand(those()),
        discard_at_random(you(), Amount::Fixed(1)),
        shuffle(you()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
