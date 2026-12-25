// Generated from the card store by `just card header`: notes go below the end marker.
//! Infiltrator il-Kor {4}{U}
//! Creature — Kor Rogue, 3/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Suspend 2—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it
//! with two time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread b01631ef171c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfiltratorIlKor
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::suspend(2, mana("{1}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
