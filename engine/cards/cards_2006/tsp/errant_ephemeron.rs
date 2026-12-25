// Generated from the card store by `just card header`: notes go below the end marker.
//! Errant Ephemeron {6}{U}
//! Creature — Illusion, 4/4
//!
//! Flying
//! Suspend 4—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it
//! with four time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread c667b8c2aee2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErrantEphemeron
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::suspend(4, mana("{1}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
