// Generated from the card store by `just card header`: notes go below the end marker.
//! Words of Worship {2}{W}
//! Enchantment
//!
//! {1}: The next time you would draw a card this turn, you gain 5 life instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordsOfWorship
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .effect(&replace_next_draw(you(), &gain_life(you(), 5)))])
    .card();
