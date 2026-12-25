// Generated from the card store by `just card header`: notes go below the end marker.
//! Leo's Guidance {2}{W}
//! Instant
//!
//! Put a +1/+1 counter on each of up to three target creatures. Untap them.
// End of the generated card header.
// Provisional (unread 7a5dbdd35101, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeosGuidance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Untap(target()),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
