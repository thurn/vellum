// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Gargantua {4}{B}{B}
//! Creature — Phyrexian Horror, 4/4
//!
//! When this creature enters, you draw two cards and you lose 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianGargantua
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 2),
        lose_life(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).says_you_at(&[0, 1]).joined(&[Join::And])])
    .card();
