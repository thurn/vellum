// Generated from the card store by `just card header`: notes go below the end marker.
//! Drifting Shade {3}{B}
//! Creature — Shade, 1/1
//!
//! Flying
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread e60ebe61bfbc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DriftingShade
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
