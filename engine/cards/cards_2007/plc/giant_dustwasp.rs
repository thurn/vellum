// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Dustwasp {3}{G}{G}
//! Creature — Insect, 3/3
//!
//! Flying
//! Suspend 4—{1}{G} (Rather than cast this card from your hand, you may pay {1}{G} and exile it
//! with four time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread e1cf5f37b3da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantDustwasp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::suspend(4, mana("{1}{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
