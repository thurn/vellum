// Generated from the card store by `just card header`: notes go below the end marker.
//! Constable of the Realm {4}{W}
//! Creature — Giant Soldier, 3/3
//!
//! Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two
//! +1/+1 counters on it and it becomes renowned.)
//! Whenever one or more +1/+1 counters are put on this creature, exile up to one other target
//! nonland permanent until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (unread f7e16eae52cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConstableOfTheRealm
    .abilities(&[
        Ability::renown(2),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .other(),
        )
        .effect(&exile_until_this_leaves(target())),
    ])
    .card();
