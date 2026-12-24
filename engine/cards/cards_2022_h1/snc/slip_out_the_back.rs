// Generated from the card store by `just card header`: notes go below the end marker.
//! Slip Out the Back {U}
//! Instant
//!
//! Put a +1/+1 counter on target creature. It phases out. (Treat it and anything attached to it as
//! though they don't exist until its controller's next turn.)
// End of the generated card header.
// Provisional (unread 52d295d716b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlipOutTheBack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            phase_out(target()),
        ]))])
    .card();
