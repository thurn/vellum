// Generated from the card store by `just card header`: notes go below the end marker.
//! Funeral Rites {2}{B}
//! Sorcery
//!
//! You draw two cards, lose 2 life, then mill two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuneralRites
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        lose_life(you(), 2),
        mill(you(), 2),
    ]))])
    .card();
