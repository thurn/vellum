// Generated from the card store by `just card header`: notes go below the end marker.
//! Blink Dog {2}{W}
//! Creature — Dog, 1/1
//!
//! Double strike
//! Teleport — {3}{W}: This creature phases out. (Treat it and anything attached to it as though
//! they don't exist until your next turn.)
// End of the generated card header.
// Provisional (unread f15861faeea7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkDog
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&phase_out(this()))])
    .flavor_words(&[FlavorWord::new(0, "Teleport")])
    .card();
