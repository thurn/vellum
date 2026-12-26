// Generated from the card store by `just card header`: notes go below the end marker.
//! Mastermind's Acquisition {2}{B}{B}
//! Sorcery
//!
//! Choose one —
//! • Search your library for a card, put it into your hand, then shuffle.
//! • Put a card you own from outside the game into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MastermindsAcquisition
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&search(you(), Filter::Any, Found::ToHand), &[]),
        Mode::new(&wish(Filter::Any), &[]),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
