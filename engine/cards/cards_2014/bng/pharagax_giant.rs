// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharagax Giant {4}{R}
//! Creature — Giant, 3/3
//!
//! Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, this creature deals 5 damage to each
//! opponent.
// End of the generated card header.
// Provisional (unread 82bf1b33547a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PharagaxGiant
    .abilities(&[
        Ability::tribute(2),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();
