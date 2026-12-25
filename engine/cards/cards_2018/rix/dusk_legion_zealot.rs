// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Legion Zealot {1}{B}
//! Creature — Vampire Soldier, 1/1
//!
//! When this creature enters, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread b7c9afc373fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskLegionZealot
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
