// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclaw Thrash {3}{U}{R}
//! Artifact Creature — Lizard Warrior, 4/4
//!
//! Whenever this creature attacks, flip a coin. If you win the flip, this creature gets +1/+1 and
//! gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 6de429b0d0de, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyclawThrash
    .abilities(&[whenever_attacks(&sequence(&[
        flip_coin(you()),
        if_then(
            if_you_win_the_flip(),
            &modify(
                this(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
