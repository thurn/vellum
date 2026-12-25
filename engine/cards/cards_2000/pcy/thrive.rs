// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrive {X}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on each of X target creatures.
// End of the generated card header.
// Provisional (unread 008e5b86c74e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thrive
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
