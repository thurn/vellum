// Generated from the card store by `just card header`: notes go below the end marker.
//! Colos Yearling {2}{R}
//! Creature — Goat Beast, 1/1
//!
//! Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread e30cc9f7e00d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColosYearling
    .keywords(Keywords::MOUNTAINWALK)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
