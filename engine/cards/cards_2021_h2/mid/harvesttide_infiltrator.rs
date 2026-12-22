// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvesttide Infiltrator {2}{R}
//! Creature — Human Werewolf, 3/2
//!
//! Trample
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Harvesttide Assailant
//! Creature — Werewolf, 4/4
//!
//! Trample
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 3f313f75a1ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HarvesttideInfiltrator,
    PrintedShape::HarvesttideInfiltrator,
    &[
        Printed::HarvesttideInfiltrator
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::daybound()]),
        Printed::HarvesttideAssailant
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::nightbound()]),
    ],
);
