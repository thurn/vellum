// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Halberdier {4}{R}
//! Creature — Human Warrior, 4/1
//!
//! First strike
//! Suspend 4—{R} (Rather than cast this card from your hand, you may pay {R} and exile it with four
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread 24934baa5975, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonHalberdier
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::suspend(4, mana("{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
