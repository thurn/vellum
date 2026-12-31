// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Stormdrake {1}{U}
//! Creature — Drake, 3/2
//!
//! Flying, hexproof from activated and triggered abilities
//! When this creature enters, exchange control of this creature and target creature an opponent
//! controls. If you do, you get {E}{E}{E}{E}, then sacrifice that creature unless you pay an amount
//! of {E} equal to its mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolatileStormdrake
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF_FROM_ABILITIES))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            exchange_control(this(), target()),
            if_then(
                if_you_do(),
                &sequence(&[
                    add_player_counters(you(), CounterKind::Energy, 4),
                    unless(
                        &sacrifice(target()),
                        you(),
                        Cost::part(&CostPart::PayCountersFor(
                            CounterKind::Energy,
                            &Amount::ManaValue(target()),
                        )),
                    ),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Volatile Stormdrake has hexproof from a triggered ability")
            .interaction(&[Card::RavenousChupacabra])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::RavenousChupacabra])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::VolatileStormdrake])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::RavenousChupacabra),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::VolatileStormdrake,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::RavenousChupacabra,
                    count: 1,
                }),
            ]),
        Scenario::new("Volatile Stormdrake can be targeted by Murder")
            .interaction(&[Card::Murder])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Murder])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::VolatileStormdrake])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Murder),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::VolatileStormdrake),
                    count: 1,
                }),
            ]),
    ];
}
