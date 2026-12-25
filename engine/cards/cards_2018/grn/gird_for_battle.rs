// Generated from the card store by `just card header`: notes go below the end marker.
//! Gird for Battle {W}
//! Sorcery
//!
//! Put a +1/+1 counter on each of up to two target creatures.
// End of the generated card header.
// Provisional (unread 5e3ca357afb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GirdForBattle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
