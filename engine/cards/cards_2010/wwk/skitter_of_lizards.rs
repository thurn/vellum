// Generated from the card store by `just card header`: notes go below the end marker.
//! Skitter of Lizards {R}
//! Creature — Lizard, 1/1
//!
//! Multikicker {1}{R} (You may pay an additional {1}{R} any number of times as you cast this
//! spell.)
//! Haste
//! This creature enters with a +1/+1 counter on it for each time it was kicked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitterOfLizards
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Paid(PaidAmount::TimesKicked),
    ))])
    .casting(&[CastingOption::Multikicker(mana("{1}{R}"))])
    .card();
