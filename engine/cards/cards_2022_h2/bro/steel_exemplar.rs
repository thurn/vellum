// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Exemplar {5}
//! Artifact Creature — Wizard, 4/4
//!
//! Trample
//! This creature enters with two +1/+1 counters on it unless two or more colors of mana were spent
//! to cast it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ONE_COLOR_AT_MOST: Condition = Condition::Not(&Condition::Compare(
    Amount::Paid(PaidAmount::ColorsSpent),
    Comparison::AtLeast,
    Amount::Fixed(2),
));

pub static CARD: CardDef = Printed::SteelExemplar
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&ONE_COLOR_AT_MOST)])
    .card();
