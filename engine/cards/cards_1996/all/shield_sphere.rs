// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield Sphere {0}
//! Artifact Creature — Wall, 0/6
//!
//! Defender
//! Whenever this creature blocks, put a -0/-1 counter on it.
// End of the generated card header.
// Provisional (unread 75cba9cbbcbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldSphere
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&add_counters(
        this(),
        CounterKind::MinusZeroMinusOne,
        1,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
