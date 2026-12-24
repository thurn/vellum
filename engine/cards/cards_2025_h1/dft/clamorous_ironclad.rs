// Generated from the card store by `just card header`: notes go below the end marker.
//! Clamorous Ironclad {3}{R}
//! Artifact — Vehicle, 6/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 6515ed42a93b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClamorousIronclad
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::crew(3), Ability::cycling(mana("{R}"))])
    .card();
