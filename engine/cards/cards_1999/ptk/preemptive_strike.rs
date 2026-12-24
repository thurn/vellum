// Generated from the card store by `just card header`: notes go below the end marker.
//! Preemptive Strike {1}{U}
//! Instant
//!
//! Counter target creature spell.
// End of the generated card header.
// Provisional (unread 244829cc1f26, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PreemptiveStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target()))])
    .card();
