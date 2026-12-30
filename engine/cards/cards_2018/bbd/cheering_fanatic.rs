// Generated from the card store by `just card header`: notes go below the end marker.
//! Cheering Fanatic {1}{R}
//! Creature — Goblin, 2/2
//!
//! Whenever this creature attacks, choose a card name. Spells with the chosen name cost {1} less to
//! cast this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CheeringFanatic
    .abilities(&[whenever_attacks(&sequence(&[
        choose_value(you(), ChosenKind::CardName),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::SpellCosts {
                    spells: Filter::Chosen(ChosenKind::CardName),
                    change: SpellCost::Less(1),
                    nth: None,
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FANATIC: &str = Card::CheeringFanatic;
    const STRIKE: &str = Card::LightningStrike;
    const DIVINATION: &str = Card::Divination;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Mountains can't cast two {1}{R} spells without the reduction.
        Scenario::new("the named spell costs {1} less for every player")
            .interaction(&[STRIKE])
            .battlefield(P0, &[FANATIC, Card::Mountain])
            .hand(P0, &[STRIKE])
            .library(P0, &[Card::Mountain])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[STRIKE])
            .library(P1, &[Card::Mountain])
            .actions(&[
                ME.attacks_with(FANATIC),
                Resolve,
                ME.names(STRIKE),
                ME.casts(STRIKE),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.passes(),
                THEM.casts(STRIKE),
                THEM.targets_player(ME),
                ME.life(17),
            ]),
        Scenario::new("only generic mana is reduced: {2}{U} still asks for the blue")
            .interaction(&[DIVINATION])
            .battlefield(P0, &[FANATIC, Card::Island, Card::Mountain])
            .hand(P0, &[DIVINATION])
            .library(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .actions(&[
                ME.attacks_with(FANATIC),
                Resolve,
                ME.names(DIVINATION),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(DIVINATION),
                Resolve,
            ]),
        Scenario::new("a name the spell doesn't have changes no cost")
            .interaction(&[STRIKE])
            .battlefield(P0, &[FANATIC, Card::Mountain, Card::Mountain])
            .hand(P0, &[STRIKE])
            .library(P0, &[Card::Mountain])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FANATIC),
                Resolve,
                ME.names(Card::Mountain),
                ME.casts(STRIKE),
                ME.targets_player(THEM),
                ME.tapped(Card::Mountain, 2),
            ]),
        // Two {1}{R} Strikes on two Mountains: each costs {R}.
        Scenario::new("the same name chosen twice takes {2} off, but never the colored mana")
            .interaction(&[STRIKE])
            .battlefield(P0, &[FANATIC, FANATIC, Card::Mountain])
            .hand(P0, &[STRIKE])
            .library(P0, &[Card::Mountain])
            .actions(&[
                ME.attacks_with(FANATIC),
                ME.attacks_with(FANATIC),
                Resolve,
                ME.names(STRIKE),
                Resolve,
                ME.names(STRIKE),
                ME.casts(STRIKE),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        // One Mountain for each spell: each name keeps its own reduction.
        Scenario::new("a second name leaves the first reduction in place")
            .interaction(&[STRIKE, DIVINATION])
            .battlefield(
                P0,
                &[FANATIC, FANATIC, Card::Mountain, Card::Island, Card::Island],
            )
            .hand(P0, &[STRIKE, DIVINATION])
            .library(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FANATIC),
                ME.attacks_with(FANATIC),
                Resolve,
                ME.names(STRIKE),
                Resolve,
                ME.names(DIVINATION),
                ME.casts(STRIKE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(DIVINATION),
                Resolve,
                THEM.life(13),
            ]),
        Scenario::new("the reduction helps the third of three players too")
            .interaction(&[STRIKE])
            .seats(3)
            .battlefield(P0, &[FANATIC])
            .library(P0, &[Card::Mountain])
            .library(P1, &[Card::Mountain])
            .battlefield(P2, &[Card::Mountain])
            .hand(P2, &[STRIKE])
            .library(P2, &[Card::Mountain])
            .actions(&[
                ME.attacks_with(FANATIC),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                Resolve,
                ME.names(STRIKE),
                Player(P2).casts(STRIKE),
                Player(P2).targets_player(ME),
                ME.life(17),
            ]),
    ];
}
