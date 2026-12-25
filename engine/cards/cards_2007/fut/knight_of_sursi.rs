// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Sursi {3}{W}
//! Creature — Human Knight, 2/2
//!
//! Flying; flanking (Whenever a creature without flanking blocks this creature, the blocking
//! creature gets -1/-1 until end of turn.)
//! Suspend 3—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with
//! three time counters on it. At the beginning of your upkeep, remove a time counter. When the last
//! is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread bfe1dc9e1856, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfSursi
    .keywords(Keywords::FLANKING.union(Keywords::FLYING))
    .abilities(&[
        Ability::suspend(3, mana("{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::flanking(),
    ])
    .card();
