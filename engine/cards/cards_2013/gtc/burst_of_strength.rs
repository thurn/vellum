// Generated from the card store by `just card header`: notes go below the end marker.
//! Burst of Strength {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature and untap it.
// End of the generated card header.
// Provisional (unread 9404d7a8b155, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurstOfStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Untap(target()),
        ]))])
    .card();
