// Generated from the card store by `just card header`: notes go below the end marker.
//! Audacious Thief {2}{B}
//! Creature — Human Rogue, 2/2
//!
//! Whenever this creature attacks, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AudaciousThief
    .abilities(&[whenever_attacks(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
