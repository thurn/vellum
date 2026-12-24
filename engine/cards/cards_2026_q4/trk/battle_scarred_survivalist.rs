// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle-Scarred Survivalist {1}{B}
//! Creature — Klingon Scout, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever another creature dies, put a +1/+1 counter on this creature. This ability triggers only
//! once each turn.
// End of the generated card header.
// Provisional (unread 6654aad6915f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleScarredSurvivalist
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .triggers_once_each_turn()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
