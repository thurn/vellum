// Generated from the card store by `just card header`: notes go below the end marker.
//! Foxfire Oak {5}{G}
//! Creature — Treefolk Shaman, 3/6
//!
//! {R/G}{R/G}{R/G}: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 747017273092, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoxfireOak
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/G}{R/G}{R/G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
