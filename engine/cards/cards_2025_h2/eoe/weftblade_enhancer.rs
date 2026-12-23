// Generated from the card store by `just card header`: notes go below the end marker.
//! Weftblade Enhancer {5}{W}
//! Creature — Drix Artificer, 3/4
//!
//! When this creature enters, put a +1/+1 counter on each of up to two target creatures.
//! Warp {2}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::WeftbladeEnhancer
        .abilities(&[
            when_enters(&add_counters(target(), CounterKind::PlusOne, 1))
                .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature())),
        ])
        .casting(&[CastingOption::Warp(mana("{2}{W}"))])
        .card();
