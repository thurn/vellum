// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenetic Efreet {1}{U}{R}
//! Creature — Efreet, 2/1
//!
//! Flying
//! {0}: Flip a coin. If you win the flip, this creature phases out. If you lose the flip, sacrifice
//! this creature. (While it's phased out, it's treated as though it doesn't exist. It phases in
//! before you untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 3a974bc42856, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreneticEfreet
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_win_the_flip(), &phase_out(this())),
            if_then(if_you_lose_the_flip(), &sacrifice(this())),
        ])),
    ])
    .card();
