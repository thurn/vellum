// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune-Cervin Rider {3}{W}
//! Creature — Elf Knight, 2/2
//!
//! Flying
//! {G/W}{G/W}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread f6c8e1c084b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneCervinRider
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G/W}{G/W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
