// Generated from the card store by `just card header`: notes go below the end marker.
//! Read the Bones {2}{B}
//! Sorcery
//!
//! Scry 2, then draw two cards. You lose 2 life. (To scry 2, look at the top two cards of your
//! library, then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 22fd2fc5a132, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReadTheBones
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 2),
        draw(you(), 2),
        lose_life(you(), 2),
    ]))])
    .card();
