// Generated from the card store by `just card header`: notes go below the end marker.
//! Machine Man, Model X-51 {4}
//! Legendary Artifact Creature — Robot Hero, 2/3
//!
//! Whenever you cast a noncreature spell, put a +1/+1 counter on Machine Man and he gains flying
//! until end of turn.
// End of the generated card header.
// Provisional (unread 57f876daa3cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MachineManModelX51
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
