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
// Provisional (unread 3608b1e45ce1, rulings, ui): `just set debt` says what is left to settle.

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
