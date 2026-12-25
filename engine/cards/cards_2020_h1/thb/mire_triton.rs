// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire Triton {1}{B}
//! Creature — Zombie Merfolk, 2/1
//!
//! Deathtouch
//! When this creature enters, mill two cards and you gain 2 life. (To mill two cards, put the top
//! two cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread 4d22b4bd6e16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MireTriton
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 2),
        gain_life(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
