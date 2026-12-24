// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Wurm {3}{R}
//! Creature — Wurm, 5/4
//!
//! When this creature enters, flip a coin. If you lose the flip, return this creature to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread cec6842b50b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildWurm
    .abilities(&[when_enters(&sequence(&[
        flip_coin(you()),
        if_then(if_you_lose_the_flip(), &return_to_hand(this())),
    ]))])
    .card();
