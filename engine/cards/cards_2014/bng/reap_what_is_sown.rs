// Generated from the card store by `just card header`: notes go below the end marker.
//! Reap What Is Sown {1}{G}{W}
//! Instant
//!
//! Put a +1/+1 counter on each of up to three target creatures.
// End of the generated card header.
// Provisional (unread 58c1a272adb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapWhatIsSown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
