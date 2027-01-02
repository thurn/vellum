// Generated from the card store by `just card header`: notes go below the end marker.
//! Cheering Crowd {1}{R/G}
//! Creature — Human Citizen, 2/2
//!
//! At the beginning of each player's first main phase, that player may put a +1/+1 counter on this
//! creature. If they do, they add {C} for each counter on it.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHEER: Effect = sequence(&[
    may(
        Players::ThatPlayer,
        &player_adds_counters(Players::ThatPlayer, this(), CounterKind::PlusOne, 1),
    ),
    if_then(
        Condition::Did,
        &add_mana_of_kind(
            Players::ThatPlayer,
            ManaColor::Colorless,
            Amount::AllCounters(&Objects::This),
        ),
    ),
]);

pub static CARD: CardDef = Printed::CheeringCrowd
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::EachPlayer))
            .effect(&CHEER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROWD: &str = Card::CheeringCrowd;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each player in turn puts a counter on it and adds mana for them all")
            .at(1, P0, TurnStep::Upkeep)
            .permanents(
                P0,
                &[Permanent::new(CROWD).counters(CounterKind::PlusOne, 1)],
            )
            .hand(P0, &[Prop::Equipment])
            .hand(P1, &[Prop::Equipment])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.counters(CROWD, CounterKind::PlusOne, 2),
                ME.mana(ManaColor::Colorless, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                Resolve,
                THEM.yes(),
                ME.counters(CROWD, CounterKind::PlusOne, 3),
                THEM.mana(ManaColor::Colorless, 3),
                ME.mana(ManaColor::Colorless, 0),
            ]),
        Scenario::new("An opponent who puts no counter on it adds no mana")
            .at(2, P1, TurnStep::Upkeep)
            .permanents(
                P0,
                &[Permanent::new(CROWD).counters(CounterKind::PlusOne, 2)],
            )
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                Resolve,
                THEM.no(),
                ME.counters(CROWD, CounterKind::PlusOne, 2),
                THEM.mana(ManaColor::Colorless, 0),
            ]),
    ];
}
