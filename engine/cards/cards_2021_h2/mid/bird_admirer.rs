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
// Provisional (unread 8cc45c6f3b90, rulings, ui): `just set debt` says what is left to settle.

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
