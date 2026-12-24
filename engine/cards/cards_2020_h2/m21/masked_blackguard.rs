// Generated from the card store by `just card header`: notes go below the end marker.
//! Masked Blackguard {1}{B}
//! Creature — Human Rogue, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! {2}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ad5812b49e0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskedBlackguard
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
