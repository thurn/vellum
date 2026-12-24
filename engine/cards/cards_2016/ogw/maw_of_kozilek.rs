// Generated from the card store by `just card header`: notes go below the end marker.
//! Maw of Kozilek {3}{R}
//! Creature — Eldrazi Drone, 2/5
//!
//! Devoid (This card has no color.)
//! {C}: This creature gets +2/-2 until end of turn. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 0f30c2580501, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MawOfKozilek
    .keywords(Keywords::DEVOID)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{C}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
