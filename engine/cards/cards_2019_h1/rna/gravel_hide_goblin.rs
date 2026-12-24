// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravel-Hide Goblin {1}{R}
//! Creature — Goblin Shaman, 2/1
//!
//! {3}{G}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 3ace13577571, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravelHideGoblin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
