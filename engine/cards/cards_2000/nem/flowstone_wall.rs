// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Wall {2}{R}
//! Creature — Wall, 0/6
//!
//! Defender (This creature can't attack.)
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread aa426eb878df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneWall
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
