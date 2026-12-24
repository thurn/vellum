// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Crusader {2}{W}
//! Creature — Soltari Knight, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! {1}{W}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 382fa7b60a49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariCrusader
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
