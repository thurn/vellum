// Generated from the card store by `just card header`: notes go below the end marker.
//! Marble Gargoyle {2}{W}
//! Artifact Creature — Gargoyle, 2/2
//!
//! Flying
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 75bbc83e67dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarbleGargoyle
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
