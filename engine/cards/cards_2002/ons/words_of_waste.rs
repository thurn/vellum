// Generated from the card store by `just card header`: notes go below the end marker.
//! Words of Waste {2}{B}
//! Enchantment
//!
//! {1}: The next time you would draw a card this turn, each opponent discards a card instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordsOfWaste
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .effect(&replace_next_draw(you(), &discard(each_opponent(), 1)))])
    .card();
