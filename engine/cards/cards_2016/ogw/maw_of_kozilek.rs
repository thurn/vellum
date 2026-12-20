// Generated from the card store by `just card header`: notes go below the end marker.
//! Maw of Kozilek {3}{R}
//! Creature — Eldrazi Drone, 2/5
//!
//! Devoid (This card has no color.)
//! {C}: This creature gets +2/-2 until end of turn. ({C} represents colorless mana.)
// End of the generated card header.
// Phase draft 0f30c2580501: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
