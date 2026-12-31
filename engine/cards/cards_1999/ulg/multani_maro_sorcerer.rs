// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani, Maro-Sorcerer {4}{G}{G}
//! Legendary Creature — Elemental Sorcerer, */*
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Multani's power and toughness are each equal to the total number of cards in all players' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultaniMaroSorcerer
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&hand_of(&Players::EachPlayer)),
            &Amount::Count(&hand_of(&Players::EachPlayer)),
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hall of the Bandit Lord lets Multani and the Ibex attack at once")
                .interaction(&[Card::HallOfTheBanditLord, Card::PathbreakerIbex])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::HallOfTheBanditLord,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[Card::MultaniMaroSorcerer, Card::PathbreakerIbex])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::MultaniMaroSorcerer),
                    Action::choose(P0, DecisionKind::Attacker, Card::MultaniMaroSorcerer),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P0, Card::PathbreakerIbex),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::MultaniMaroSorcerer),
                    Action::choose(P0, DecisionKind::Attacker, Card::PathbreakerIbex),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 4,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 14,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::HallOfTheBanditLord,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::MultaniMaroSorcerer,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::PathbreakerIbex,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::PathbreakerIbex,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::MultaniMaroSorcerer,
                        count: 1,
                    }),
                ]),
        ];
}
