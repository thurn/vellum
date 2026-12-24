// Generated from the card store by `just card header`: notes go below the end marker.
//! Granite Gargoyle {2}{R}
//! Creature — Gargoyle, 2/2
//!
//! Flying
//! {R}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 5f7956f7888b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraniteGargoyle
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
