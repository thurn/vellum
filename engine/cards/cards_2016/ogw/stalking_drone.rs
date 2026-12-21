// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Drone {1}{G}
//! Creature — Eldrazi Drone, 2/2
//!
//! Devoid (This card has no color.)
//! {C}: This creature gets +1/+2 until end of turn. Activate only once each turn. ({C} represents
//! colorless mana.)
// End of the generated card header.
// Phase draft 00dacba8de1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::activated(Cost::mana(mana("{C}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
