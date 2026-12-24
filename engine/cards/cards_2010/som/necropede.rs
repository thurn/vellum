// Generated from the card store by `just card header`: notes go below the end marker.
//! Necropede {2}
//! Artifact Creature — Phyrexian Insect, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! When this creature dies, you may put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread 706c2af08ddf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necropede
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &add_counters(target(), CounterKind::MinusOne, 1),
        ))])
    .card();
