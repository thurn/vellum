// Generated from the card store by `just card header`: notes go below the end marker.
//! Force of Nature {2}{G}{G}{G}{G}
//! Creature — Elemental, 8/8
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! At the beginning of your upkeep, this creature deals 8 damage to you unless you pay
//! {G}{G}{G}{G}.
// End of the generated card header.
// Phase draft aa70b8baaecc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ForceOfNature
        .keywords(Keywords::TRAMPLE)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                &unless_pays(&deal_damage_to(you(), 8), you(), mana("{G}{G}{G}{G}")),
            ),
        ])
        .card();
