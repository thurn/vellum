// Generated from the card store by `just card header`: notes go below the end marker.
//! Frozen Shade {2}{B}
//! Creature — Shade, 0/1
//!
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread a58b84bf449f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrozenShade
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
