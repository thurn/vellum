// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Trumpeter {1}{B}
//! Creature — Human Shaman, 1/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {3}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft fdd5eb6bf1a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosTrumpeter
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
