// Generated from the card store by `just card header`: notes go below the end marker.
//! Stadium Vendors {3}{R}
//! Creature — Goblin, 3/3
//!
//! When this creature enters, choose a player. That player adds two mana of any one color they
//! choose.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{ManaGain, OneColorTerms};

pub static CARD: CardDef = Printed::StadiumVendors
    .abilities(&[when_enters(&sequence(&[
        choose_value(you(), ChosenKind::Player),
        Effect::Mana(ManaGain::OfOneColor {
            player: Players::Chosen,
            amount: Amount::Fixed(2),
            terms: OneColorTerms::PLAIN,
        }),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
