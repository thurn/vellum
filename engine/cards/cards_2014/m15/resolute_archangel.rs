// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Archangel {5}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! When this creature enters, if your life total is less than your starting life total, it becomes
//! equal to your starting life total.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoluteArchangel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Life(you()),
            Comparison::LessThan,
            Amount::StartingLife(you()),
        ))
        .effect(&set_life(you(), Amount::StartingLife(you())))])
    .card();
