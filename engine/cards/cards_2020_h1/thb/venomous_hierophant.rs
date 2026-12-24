// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomous Hierophant {3}{B}
//! Creature — Gorgon Cleric, 3/3
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread b1c8fd2dc826, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomousHierophant
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&mill(you(), 3))])
    .card();
