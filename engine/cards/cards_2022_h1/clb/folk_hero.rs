// Generated from the card store by `just card header`: notes go below the end marker.
//! Folk Hero {1}{W}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever you cast a spell that shares a creature type with
//! this creature, draw a card. This ability triggers only once each turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FolkHero
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::SharesCreatureTypeWithThis,
    ))
    .effect(&draw(you(), 1))
    .triggers_once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERO: &str = Card::FolkHero;
    const GUT: &str = Card::GutTrueSoulZealot;
    const GOBLIN: &str = Card::GoblinGuide;

    /// A three-seat Commander game in P0's first main phase. P0's commanders are Gut, a Goblin
    /// Shaman, and Folk Hero, and both are on the battlefield.
    const POD: Scenario = Scenario::new("pod")
        .interaction(&[GUT, GOBLIN])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .commander(P0, GUT)
        .commander(P0, HERO)
        .command_zone(P1, &[Prop::Flier])
        .command_zone(P2, &[Prop::Flier])
        .library(P0, &[Card::Plains, Card::Plains, Card::Plains])
        .library(P1, &[Card::Plains, Card::Plains, Card::Plains]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("the first Goblin spell a turn draws a card for Gut, and a second draws none")
            .battlefield(P0, &[HERO, GUT, Card::Mountain, Card::Mountain])
            .hand(P0, &[GOBLIN, GOBLIN])
            .actions(&[
                ME.casts(GOBLIN),
                stack(2),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 1),
                Resolve,
                ME.casts(GOBLIN),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.controls(GOBLIN, 2),
            ]),
        POD.titled("a spell with no creature type of Gut's draws nothing and the next Goblin does")
            .battlefield(P0, &[HERO, GUT, Card::Mountain, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla, GOBLIN])
            .actions(&[
                ME.casts(Prop::Vanilla),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 0),
                // It did not use up the turn's one trigger either.
                ME.casts(GOBLIN),
                stack(2),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        POD.titled("once Folk Hero is gone a Goblin spell draws nothing")
            .interaction(&[GUT, GOBLIN, Card::Disenchant])
            .battlefield(P0, &[HERO, GUT, Card::Mountain, Card::Plains, Card::Plains])
            .hand(P0, &[Card::Disenchant, GOBLIN])
            .actions(&[
                ME.casts(Card::Disenchant),
                Resolve,
                // Its owner leaves the commander in the graveyard.
                ME.no(),
                ME.controls(HERO, 0),
                ME.casts(GOBLIN),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 0),
            ]),
        POD.titled("whoever steals the commander draws for their own Goblin spell")
            .interaction(&[GUT, GOBLIN, Card::ActOfTreason])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[HERO, GUT])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P1, &[Card::ActOfTreason, GOBLIN])
            .actions(&[
                THEM.casts(Card::ActOfTreason),
                Resolve,
                THEM.controls(GUT, 1),
                THEM.casts(GOBLIN),
                stack(2),
                Resolve,
                THEM.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Plains, 0),
            ]),
    ];
}
