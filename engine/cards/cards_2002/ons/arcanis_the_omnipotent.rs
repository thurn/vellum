// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcanis the Omnipotent {3}{U}{U}{U}
//! Legendary Creature — Wizard, 3/4
//!
//! {T}: Draw three cards.
//! {2}{U}{U}: Return Arcanis to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcanisTheOmnipotent
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&draw(you(), 3)),
        Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
