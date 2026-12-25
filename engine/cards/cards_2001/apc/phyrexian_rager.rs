// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Rager {2}{B}
//! Creature — Phyrexian Horror, 2/2
//!
//! When this creature enters, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread 352a3333ccc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianRager
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
