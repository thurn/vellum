// Generated from the card store by `just card header`: notes go below the end marker.
//! Shady Traveler {2}{B}
//! Creature — Human Werewolf, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Stalking Predator
//! Creature — Werewolf, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 3608b1e45ce1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ShadyTraveler,
    PrintedShape::ShadyTraveler,
    &[
        Printed::ShadyTraveler
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::daybound()]),
        Printed::StalkingPredator
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::nightbound()]),
    ],
);
