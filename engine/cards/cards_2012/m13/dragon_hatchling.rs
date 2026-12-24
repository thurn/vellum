// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Hatchling {1}{R}
//! Creature — Dragon, 0/1
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread de33a6387e25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonHatchling
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
