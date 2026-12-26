// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar Scavenger {4}{B}
//! Creature — Zombie Bird, 2/3
//!
//! Flying
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! Whenever another creature you control dies, put a +1/+1 counter on this creature. It gains haste
//! until end of turn if it exploited that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarScavenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Dies,
                    vellum_card::Subject::Another(creature_you_control()),
                )
            },
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::ExploitedByThis,
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();
