// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Solifuge {2}{R/G}{R/G}
//! Creature — Insect, 4/1
//!
//! ({R/G} can be paid with either {R} or {G}.)
//! Trample; haste; shroud (This creature can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread 610190b873c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantSolifuge
    .keywords(
        Keywords::HASTE
            .union(Keywords::SHROUD)
            .union(Keywords::TRAMPLE),
    )
    .card();
