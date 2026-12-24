// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Water {1}{U}{U}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! {U}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a4e1bf3b4477, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfWater
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
