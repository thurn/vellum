// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Depleter {2}{B}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! {1}{C}: Target opponent loses 1 life and you gain 1 life. ({C} represents colorless mana.)
// End of the generated card header.
// Phase draft 8bde173026e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceDepleter
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{C}")))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ]))])
    .card();
