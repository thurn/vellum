// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirtwater Wraith {3}{B}
//! Creature — Wraith, 1/3
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {B}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread d869fb13256b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirtwaterWraith
    .keywords(Keywords::SWAMPWALK)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
