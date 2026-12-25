// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpulent Corpse {5}{B}
//! Creature — Zombie, 3/3
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Suspend 5—{B} (Rather than cast this card from your hand, you may pay {B} and exile it with five
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread c141bc972166, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpulentCorpse
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::suspend(5, mana("{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
