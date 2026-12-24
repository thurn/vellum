// Generated from the card store by `just card header`: notes go below the end marker.
//! Segmented Wurm {3}{R}{G}
//! Creature — Wurm, 5/5
//!
//! Whenever this creature becomes the target of a spell or ability, put a -1/-1 counter on it.
// End of the generated card header.
// Provisional (unread 948139213eb4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SegmentedWurm
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&add_counters(
            this(),
            CounterKind::MinusOne,
            1,
        )),
    ])
    .card();
