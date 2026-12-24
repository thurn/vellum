// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Drake {2}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread f5de9667fafb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerDrake
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
