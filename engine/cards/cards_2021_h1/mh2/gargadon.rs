// Generated from the card store by `just card header`: notes go below the end marker.
//! Gargadon {5}{R}{R}
//! Creature — Beast, 7/5
//!
//! Trample
//! Suspend 4—{1}{R} (Rather than cast this card from your hand, you may pay {1}{R} and exile it
//! with four time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread 2886ba90a1f8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gargadon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::suspend(4, mana("{1}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
