// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Devotee {W}
//! Creature — Human Scout, 1/2
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! {1}: Add {R}, {W}, or {B}. Activate only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduDevotee
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::mana(
            Cost::mana(mana("{1}")),
            ManaSet {
                colors: 0b00_1101,
                amount: 1,
            },
        )
        .once_each_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
