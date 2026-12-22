// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearful Villager {2}{R}
//! Creature — Human Werewolf, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Fearsome Werewolf
//! Creature — Werewolf, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 2b9a2c7fe693: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FearfulVillager,
    PrintedShape::FearfulVillager,
    &[
        Printed::FearfulVillager
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::daybound()]),
        Printed::FearsomeWerewolf
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::nightbound()]),
    ],
);
