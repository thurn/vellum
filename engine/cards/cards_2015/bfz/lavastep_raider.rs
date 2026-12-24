// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavastep Raider {R}
//! Creature — Goblin Warrior, 1/2
//!
//! {2}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 02cea2dc3466, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavastepRaider
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
