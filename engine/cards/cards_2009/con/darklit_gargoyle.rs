// Generated from the card store by `just card header`: notes go below the end marker.
//! Darklit Gargoyle {1}{W}
//! Artifact Creature — Gargoyle, 1/2
//!
//! Flying
//! {B}: This creature gets +2/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 3f0b98fa6965, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarklitGargoyle
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
