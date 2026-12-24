// Generated from the card store by `just card header`: notes go below the end marker.
//! Capashen Knight {1}{W}
//! Creature — Human Knight, 1/1
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! {1}{W}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 8d76e44b88a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapashenKnight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
