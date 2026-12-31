// Generated from the card store by `just card header`: notes go below the end marker.
//! Virulent Sliver {G}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have poisonous 1. (Whenever a Sliver deals combat damage to a player, that
//! player gets a poison counter. A player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirulentSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::poisonous(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Virulent Sliver's poisonous gives one poison counter however much damage Battle Sliver adds")
            .interaction(&[Card::BattleSliver])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::VirulentSliver, Card::BattleSliver, Card::BattleSliver])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, Card::VirulentSliver),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo { turn: 1, step: TurnStep::EndOfCombat },
                Action::assert(Assertion::PlayerCounters { player: P1, kind: CounterKind::Poison, count: 1 }),
                Action::assert(Assertion::Life { player: P1, life: 15 }),
            ]),
        Scenario::new("Fog leaves Virulent Sliver's poisonous with no damage to trigger on")
            .interaction(&[Card::Fog])
            .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::VirulentSliver])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest])
    .hand(P1, &[Card::Fog])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::choose(P0, DecisionKind::Attacker, Card::VirulentSliver),
        Action::pass(P1),
        Action::cast(P1, Card::Fog),
        Action::AdvanceTo { turn: 3, step: TurnStep::EndOfCombat },
        Action::assert(Assertion::PlayerCounters { player: P1, kind: CounterKind::Poison, count: 0 }),
        Action::assert(Assertion::Life { player: P1, life: 20 }),
    ]),
        Scenario::new("Virulent Sliver with its power cut below zero by Hydrosurge gives no poison counter")
            .interaction(&[Card::Hydrosurge])
            .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::VirulentSliver])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island])
    .hand(P1, &[Card::Hydrosurge])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::choose(P0, DecisionKind::Attacker, Card::VirulentSliver),
        Action::pass(P1),
        Action::cast(P1, Card::Hydrosurge),
        Action::AdvanceTo { turn: 3, step: TurnStep::EndOfCombat },
        Action::assert(Assertion::Pt { player: P0, card: Card::VirulentSliver, token: false, power: -4, toughness: 1 }),
        Action::assert(Assertion::PlayerCounters { player: P1, kind: CounterKind::Poison, count: 0 }),
        Action::assert(Assertion::Life { player: P1, life: 20 }),
    ]),
    ];
}
