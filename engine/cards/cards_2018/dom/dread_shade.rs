// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Shade {B}{B}{B}
//! Creature — Shade, 3/3
//!
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 704fdc6bedd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadShade
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
