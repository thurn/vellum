// Generated from the card store by `just card header`: notes go below the end marker.
//! Apex Hawks {2}{W}
//! Creature — Bird, 2/2
//!
//! Multikicker {1}{W} (You may pay an additional {1}{W} any number of times as you cast this
//! spell.)
//! Flying
//! This creature enters with a +1/+1 counter on it for each time it was kicked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApexHawks
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Paid(PaidAmount::TimesKicked),
    ))])
    .casting(&[CastingOption::Multikicker(mana("{1}{W}"))])
    .card();
