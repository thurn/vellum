// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani's Acolyte {G}{G}
//! Creature — Elf, 2/1
//!
//! Echo {G}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread a4011db83436, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultanisAcolyte
    .abilities(&[Ability::echo(mana("{G}{G}")), when_enters(&draw(you(), 1))])
    .card();
