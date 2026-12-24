// Generated from the card store by `just card header`: notes go below the end marker.
//! Tireless Hauler {4}{G}
//! Creature — Human Werewolf, 4/5
//!
//! Vigilance
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Dire-Strain Brawler
//! Creature — Werewolf, 6/6
//!
//! Vigilance
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread 7d990fddfed3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TirelessHauler,
    PrintedShape::TirelessHauler,
    &[
        Printed::TirelessHauler
            .keywords(Keywords::VIGILANCE)
            .abilities(&[Ability::daybound()]),
        Printed::DireStrainBrawler
            .keywords(Keywords::VIGILANCE)
            .abilities(&[Ability::nightbound()]),
    ],
);
