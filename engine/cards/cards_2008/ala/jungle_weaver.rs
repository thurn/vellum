// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Weaver {5}{G}{G}
//! Creature — Spider, 5/6
//!
//! Reach (This creature can block creatures with flying.)
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 1512623cceda, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleWeaver
    .keywords(Keywords::REACH)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
