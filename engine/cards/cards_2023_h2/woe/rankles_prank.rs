// Generated from the card store by `just card header`: notes go below the end marker.
//! Rankle's Prank {2}{B}{B}
//! Sorcery
//!
//! Choose one or more —
//! • Each player discards two cards.
//! • Each player loses 4 life.
//! • Each player sacrifices two creatures of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RanklesPrank
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 3),
        &[
            Mode::new(&discard(each_player(), 2), &[]),
            Mode::new(&lose_life(each_player(), 4), &[]),
            Mode::new(&sacrifice_chosen(each_player(), creature(), 2), &[]),
        ],
    ))])
    .card();
