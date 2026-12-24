// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Shadow {2}{B}{B}
//! Creature — Insect Shade, 0/4
//!
//! {1}{B}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 847ce6b425c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousShadow
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
