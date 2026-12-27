// Generated from the card store by `just card header`: notes go below the end marker.
//! Virulent Wound {B}
//! Instant
//!
//! Put a -1/-1 counter on target creature. When that creature dies this turn, its controller gets a
//! poison counter.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirulentWound
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::MinusOne, 1),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Any),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&add_player_counters(
            Players::ControllerOf(Objects::TriggeredOn),
            CounterKind::Poison,
            1,
        )),
    ])
    .card();
