// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilious Skulldweller {B}
//! Creature — Phyrexian Insect, 1/1
//!
//! Deathtouch
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// End of the generated card header.
// Provisional (unread e635eccce666, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiliousSkulldweller
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::toxic(1)])
    .card();
