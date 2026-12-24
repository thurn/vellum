// Generated from the card store by `just card header`: notes go below the end marker.
//! Parapet Watchers {2}{U}
//! Creature — Kithkin Soldier, 2/2
//!
//! {W/U}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 0cc7b7a918f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParapetWatchers
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W/U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
