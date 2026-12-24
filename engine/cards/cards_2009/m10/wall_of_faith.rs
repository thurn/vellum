// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Faith {3}{W}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ae2f86b2c9f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfFaith
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
