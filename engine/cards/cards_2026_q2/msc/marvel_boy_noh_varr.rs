// Generated from the card store by `just card header`: notes go below the end marker.
//! Marvel Boy, Noh-Varr {1}{R/W}
//! Legendary Creature — Kree Soldier Hero, 1/1
//!
//! Whenever another creature you control enters and whenever you activate a power-up ability, put a
//! +1/+1 counter on Marvel Boy.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever another creature you control enters and whenever you activate a power-up ability"
const ARRIVAL_OR_POWER_UP: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(creature_you_control()),
)
.also(&Trigger::activates_power_up(Players::You));

pub static CARD: CardDef = Printed::MarvelBoyNohVarr
    .abilities(&[
        Ability::triggered(&ARRIVAL_OR_POWER_UP).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOY: &str = Card::MarvelBoyNohVarr;
    const BRAWLER: &str = Card::BraveBrawler;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Marvel Boy's counter comes before the power-up ability resolves")
            .interaction(&[BRAWLER])
            .battlefield(P0, &[BOY, BRAWLER, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
            .actions(&[
                ME.activates(BRAWLER, 0),
                stack(2),
                Resolve,
                ME.counters(BOY, CounterKind::PlusOne, 1),
                ME.counters(BRAWLER, CounterKind::PlusOne, 0),
                Resolve,
                ME.counters(BRAWLER, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("Marvel Boy ignores an opponent's power-up ability")
            .interaction(&[BRAWLER])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BOY])
            .battlefield(P1, &[BRAWLER, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
            .actions(&[
                THEM.activates(BRAWLER, 0),
                stack(1),
                Resolve,
                ME.counters(BOY, CounterKind::PlusOne, 0),
            ]),
    ];
}
