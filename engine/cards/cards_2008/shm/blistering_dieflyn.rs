// Generated from the card store by `just card header`: notes go below the end marker.
//! Blistering Dieflyn {3}{R}
//! Creature — Imp, 0/1
//!
//! Flying
//! {B/R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 103a8fd9a590, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlisteringDieflyn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B/R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
