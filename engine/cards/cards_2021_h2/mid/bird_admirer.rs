// Generated from the card store by `just card header`: notes go below the end marker.
//! Bird Admirer {2}{G}
//! Creature — Human Archer Werewolf, 1/4
//!
//! Reach
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Wing Shredder
//! Creature — Werewolf, 3/5
//!
//! Reach
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 8cc45c6f3b90: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BirdAdmirer,
    PrintedShape::BirdAdmirer,
    &[
        Printed::BirdAdmirer
            .keywords(Keywords::REACH)
            .abilities(&[Ability::daybound()]),
        Printed::WingShredder
            .keywords(Keywords::REACH)
            .abilities(&[Ability::nightbound()]),
    ],
);
