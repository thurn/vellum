// Generated from the card store by `just card header`: notes go below the end marker.
//! Tavern Swindler {1}{B}
//! Creature — Human Rogue, 2/2
//!
//! {T}, Pay 3 life: Flip a coin. If you win the flip, you gain 6 life.
// End of the generated card header.
// Provisional (unread 4ecfe20bb1c2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TavernSwindler
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(3)])).effect(&sequence(
            &[
                flip_coin(you()),
                if_then(if_you_win_the_flip(), &gain_life(you(), 6)),
            ],
        )),
    ])
    .card();
