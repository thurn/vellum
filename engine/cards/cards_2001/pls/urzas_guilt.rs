// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Guilt {2}{U}{B}
//! Sorcery
//!
//! Each player draws two cards, then discards three cards, then loses 4 life.
// End of the generated card header.
// Provisional (unread 7208217a69bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasGuilt
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then, vellum_card::Join::Then])
        .effect(&sequence(&[
            draw(each_player(), 2),
            discard(each_player(), 3),
            lose_life(each_player(), 4),
        ]))])
    .card();
