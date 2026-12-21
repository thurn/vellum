// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter Drone {1}{B}
//! Creature — Eldrazi Drone, 2/2
//!
//! Devoid (This card has no color.)
//! {C}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a
//! creature is enough to destroy it. {C} represents colorless mana.)
// End of the generated card header.
// Phase draft 9b01feab85c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaughterDrone
    .keywords(Keywords::DEVOID)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{C}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
