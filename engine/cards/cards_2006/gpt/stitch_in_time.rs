// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitch in Time {1}{U}{R}
//! Sorcery
//!
//! Flip a coin. If you win the flip, take an extra turn after this one.
// End of the generated card header.
// Provisional (unread 841eb717a948, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StitchInTime
    .abilities(&[Ability::spell().effect(&sequence(&[
        flip_coin(you()),
        if_then(if_you_win_the_flip(), &extra_turn(you())),
    ]))])
    .card();
