// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Belcher {2}{B}
//! Creature — Zombie Beast, 5/4
//!
//! Menace
//! When this creature enters, put two -1/-1 counters on target creature you control.
//! Whenever another Zombie you control dies, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread c66408bff09d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PlagueBelcher
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 2)),
        Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
