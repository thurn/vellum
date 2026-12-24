// Generated from the card store by `just card header`: notes go below the end marker.
//! Char-Rumbler {2}{R}{R}
//! Creature — Elemental, -1/3
//!
//! Double strike
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread f4596bcf2ee2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharRumbler
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
