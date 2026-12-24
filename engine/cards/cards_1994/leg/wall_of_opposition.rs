// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Opposition {3}{R}{R}
//! Creature — Wall, 0/6
//!
//! Defender (This creature can't attack.)
//! {1}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 41a4b2808c67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfOpposition
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
