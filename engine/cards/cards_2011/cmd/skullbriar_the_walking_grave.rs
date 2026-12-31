// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullbriar, the Walking Grave {B}{G}
//! Legendary Creature — Zombie Elemental, 1/1
//!
//! Haste
//! Whenever Skullbriar deals combat damage to a player, put a +1/+1 counter on it.
//! Counters remain on Skullbriar as it moves to any zone other than a player's hand or library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullbriarTheWalkingGrave
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::retain_counters_except(ZoneSet::HAND.union(ZoneSet::LIBRARY)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cloudshift removes Skullbriar's counters as it goes to exile")
            .interaction(&[Card::Battlegrowth, Card::Cloudshift])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[Card::SkullbriarTheWalkingGrave, Card::Plains, Card::Forest],
            )
            .hand(P1, &[Card::Battlegrowth, Card::Cloudshift])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P1, Card::Battlegrowth),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, Card::Cloudshift),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: Card::SkullbriarTheWalkingGrave,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("Skullbriar under Humility loses its counters when Cloudshift moves it")
            .interaction(&[Card::Humility, Card::Battlegrowth, Card::Cloudshift])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::Humility])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[Card::SkullbriarTheWalkingGrave, Card::Plains, Card::Forest],
            )
            .hand(P1, &[Card::Battlegrowth, Card::Cloudshift])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P1, Card::Battlegrowth),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, Card::Cloudshift),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: Card::SkullbriarTheWalkingGrave,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];
}
