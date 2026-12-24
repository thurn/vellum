// Generated from the card store by `just card header`: notes go below the end marker.
//! Minotaur Sureshot {2}{R}
//! Creature — Minotaur Archer, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 499b6e5e8842, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinotaurSureshot
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
