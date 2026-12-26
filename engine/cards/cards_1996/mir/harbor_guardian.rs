// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbor Guardian {2}{W}{U}
//! Creature — Gargoyle, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever this creature attacks, defending player may draw a card.
// End of the generated card header.
// Provisional (unread ceafd58a650a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarborGuardian
    .keywords(Keywords::REACH)
    .abilities(&[whenever_attacks(&may(
        defending_player(),
        &draw(defending_player(), 1),
    ))])
    .card();
