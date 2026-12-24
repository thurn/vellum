// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Wall {1}{U}{U}
//! Creature — Wall, 0/2
//!
//! Defender (This creature can't attack.)
//! Flying
//! {U}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 58719366bb45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderWall
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
