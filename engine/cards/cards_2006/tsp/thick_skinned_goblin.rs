// Generated from the card store by `just card header`: notes go below the end marker.
//! Thick-Skinned Goblin {1}{R}
//! Creature — Goblin Shaman, 2/1
//!
//! You may pay {0} rather than pay the echo cost for permanents you control.
//! {R}: This creature gains protection from red until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThickSkinnedGoblin
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::EchoCostZero,
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::Colors(Colors::RED))],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Echo is paid with {0} while Thick-Skinned Goblin is on the battlefield")
            .interaction(&[Card::GoblinPatrol])
            .battlefield(P0, &[Card::ThickSkinnedGoblin, Card::Mountain])
            .hand(P0, &[Card::GoblinPatrol])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::GoblinPatrol),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(Card::GoblinPatrol, 1),
                ME.tapped(Card::Mountain, 0),
            ]),
        Scenario::new("After a no to {0} the echo cost itself may be paid")
            .interaction(&[Card::GoblinPatrol])
            .battlefield(P0, &[Card::ThickSkinnedGoblin, Card::Mountain])
            .hand(P0, &[Card::GoblinPatrol])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::GoblinPatrol),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.yes(),
                ME.controls(Card::GoblinPatrol, 1),
                ME.tapped(Card::Mountain, 1),
            ]),
    ];
}
