// Generated from the card store by `just card header`: notes go below the end marker.
//! Scab-Clan Berserker {1}{R}{R}
//! Creature — Human Berserker, 2/2
//!
//! Haste
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! Whenever an opponent casts a noncreature spell, if this creature is renowned, this creature
//! deals 2 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScabClanBerserker
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::renown(1),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature()))
            .only_if(&Condition::Renowned(Objects::This))
            .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BERSERKER: &str = Card::ScabClanBerserker;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A renowned Scab-Clan Berserker damages only the opponent who cast")
            .interaction(&[BOLT])
            .seats(3)
            .battlefield(P0, &[BERSERKER])
            .hand(P2, &[BOLT])
            .battlefield(P2, &[Card::Mountain])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .library(P2, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                Player(P2).passes(),
                ME.attacks_with(BERSERKER),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(18),
                ME.passes(),
                Player(P2).casts(BOLT),
                Player(P2).targets_player(ME),
                Resolve,
                Player(P2).life(18),
                Player(P1).life(18),
            ]),
        Scenario::new("A Scab-Clan Berserker that is not renowned ignores a spell")
            .interaction(&[BOLT])
            .battlefield(P0, &[BERSERKER])
            .hand(P1, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                stack(0),
                ME.life(17),
                THEM.life(20),
            ]),
        // By CR 603.4 and CR 608.2h, the first trigger still deals 2 damage after the second
        // Bolt kills the renowned Berserker before that trigger resolves.
        Scenario::new("A renowned Scab-Clan Berserker killed under its trigger still deals 2")
            .interaction(&[BOLT])
            .battlefield(P0, &[BERSERKER])
            .hand(P1, &[BOLT, BOLT])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(BERSERKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                stack(2),
                THEM.casts(BOLT),
                THEM.targets(BERSERKER),
                advance_to(1, TurnStep::End),
                ME.has(Zone::Graveyard, BERSERKER, 1),
                ME.life(17),
                THEM.life(14),
            ]),
    ];
}
