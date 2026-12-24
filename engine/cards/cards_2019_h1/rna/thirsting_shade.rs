// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirsting Shade {B}
//! Creature — Shade, 1/1
//!
//! Lifelink
//! {2}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 5ac4b987c71e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirstingShade
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
