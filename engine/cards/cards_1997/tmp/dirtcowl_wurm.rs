// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirtcowl Wurm {4}{G}
//! Creature — Wurm, 3/4
//!
//! Whenever an opponent plays a land, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirtcowlWurm
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PlaysLand,
                vellum_card::Subject::A(Filter::Any),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
