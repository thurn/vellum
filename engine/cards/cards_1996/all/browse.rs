// Generated from the card store by `just card header`: notes go below the end marker.
//! Browse {2}{U}{U}
//! Enchantment
//!
//! {2}{U}{U}: Look at the top five cards of your library, put one of them into your hand, and exile
//! the rest.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Browse
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&dig_looking(
            you(),
            Amount::Fixed(5),
            taken_into_hand(1),
            LibraryRest::Exile,
        )),
    ])
    .card();
