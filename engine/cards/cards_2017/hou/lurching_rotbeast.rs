// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurching Rotbeast {3}{B}
//! Creature — Zombie Beast, 4/2
//!
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread f77ff6616182, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurchingRotbeast
    .abilities(&[Ability::cycling(mana("{B}"))])
    .card();
