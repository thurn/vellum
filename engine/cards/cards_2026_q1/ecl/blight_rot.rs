// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Rot {2}{B}
//! Instant
//!
//! Put four -1/-1 counters on target creature.
// End of the generated card header.
// Provisional (unread edc7315d3aec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightRot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 4))])
    .card();
