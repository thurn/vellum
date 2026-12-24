// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Shepherd {5}{W}
//! Creature — Angel, 3/3
//!
//! Flying, vigilance
//! Cycling {W} ({W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 4611ca36192c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedShepherd
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::cycling(mana("{W}"))])
    .card();
