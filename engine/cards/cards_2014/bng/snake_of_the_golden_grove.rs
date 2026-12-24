// Generated from the card store by `just card header`: notes go below the end marker.
//! Snake of the Golden Grove {4}{G}
//! Creature — Snake, 4/4
//!
//! Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, you gain 4 life.
// End of the generated card header.
// Provisional (unread 483feeab03f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnakeOfTheGoldenGrove
    .abilities(&[
        Ability::tribute(3),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .effect(&gain_life(you(), 4)),
    ])
    .card();
