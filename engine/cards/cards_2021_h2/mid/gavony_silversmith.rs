// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavony Silversmith {3}{W}
//! Creature — Human Soldier, 2/3
//!
//! When this creature enters, put a +1/+1 counter on each of up to two target creatures.
// End of the generated card header.
// Provisional (unread 8293e248d2da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GavonySilversmith
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
