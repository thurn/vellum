// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Beavers {B}
//! Creature — Beaver Nightmare, 1/1
//!
//! Flying
//! When this creature enters, each opponent loses 1 life and you gain 1 life. Scry 1. (Look at the
//! top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 092ad39eba43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamBeavers
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
        scry(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop])])
    .card();
