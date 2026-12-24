// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Spirit {2}{R}
//! Creature — Spirit, 1/1
//!
//! Haste
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 0e823cd199ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnaceSpirit
    .keywords(Keywords::HASTE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
