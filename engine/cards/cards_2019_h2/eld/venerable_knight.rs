// Generated from the card store by `just card header`: notes go below the end marker.
//! Venerable Knight {W}
//! Creature — Human Knight, 2/1
//!
//! When this creature dies, put a +1/+1 counter on target Knight you control.
// End of the generated card header.
// Provisional (unread e6e0a1ebab37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenerableKnight
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
