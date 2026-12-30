// Generated from the card store by `just card header`: notes go below the end marker.
//! Quag Vampires {B}
//! Creature — Vampire Rogue, 1/1
//!
//! Multikicker {1}{B} (You may pay an additional {1}{B} any number of times as you cast this
//! spell.)
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! This creature enters with a +1/+1 counter on it for each time it was kicked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuagVampires
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Paid(PaidAmount::TimesKicked),
    ))])
    .casting(&[CastingOption::Multikicker(mana("{1}{B}"))])
    .card();
