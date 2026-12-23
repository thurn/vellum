// Generated from the card store by `just card header`: notes go below the end marker.
//! Agate-Blade Assassin {1}{B}
//! Creature — Lizard Assassin, 1/3
//!
//! Whenever this creature attacks, defending player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgateBladeAssassin
    .abilities(&[whenever_attacks(&sequence(&[
        lose_life(defending_player(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
