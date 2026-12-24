// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Sandswimmer {2}{R}{R}
//! Creature — Lizard, 3/2
//!
//! {R}: Flip a coin. If you win the flip, return this creature to its owner's hand. If you lose the
//! flip, sacrifice this creature.
// End of the generated card header.
// Provisional (unread c5d8c3bd36ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSandswimmer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_win_the_flip(), &return_to_hand(this())),
            if_then(if_you_lose_the_flip(), &sacrifice(this())),
        ])),
    ])
    .card();
