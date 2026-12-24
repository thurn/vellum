// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Nurturer {2}{G/U}
//! Creature — Elf Ranger, 3/2
//!
//! When this creature enters, return up to one other target permanent you control to its owner's
//! hand. If you do, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread b48fe2eb8ca2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirkwoodNurturer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, Filter::Whose(&Players::You)).other())
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .card();
