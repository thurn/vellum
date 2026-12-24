// Generated from the card store by `just card header`: notes go below the end marker.
//! Almighty Brushwagg {G}
//! Creature — Brushwagg, 1/1
//!
//! Trample
//! {3}{G}: This creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread d9d878a716e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlmightyBrushwagg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
