// Generated from the card store by `just card header`: notes go below the end marker.
//! Banishment {3}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, exile target nonland permanent an opponent controls and all other
//! nonland permanents your opponents control with the same name as that permanent until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const NAMESAKES: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::EachOpponent,
    filter: Filter::All(&[nonland(), Filter::SameNameAs(&THAT)]),
};

pub static CARD: CardDef = Printed::Banishment
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&exile_until_this_leaves(Objects::And(&THAT, &NAMESAKES))).target(
            &TargetSpec::permanent(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Disenchant returns what Banishment exiled")
            .interaction(&[Card::Disenchant, Card::SteelOverseer])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .seats(4)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::Banishment, Card::Disenchant])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::Memnite,
                    Card::Memnite,
                    Card::Memnite,
                    Card::Memnite,
                    Card::Memnite,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .battlefield(
                P2,
                &[
                    Card::Memnite,
                    Card::Memnite,
                    Card::Memnite,
                    Card::Memnite,
                    Card::Memnite,
                    Card::SteelOverseer,
                ],
            )
            .library(P2, &[Card::Island; 20])
            .battlefield(
                P3,
                &[
                    Card::Memnite,
                    Card::SteelOverseer,
                    Card::SteelOverseer,
                    Card::SteelOverseer,
                    Card::SteelOverseer,
                ],
            )
            .library(P3, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::cast(P0, Card::Banishment),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::choose(P0, DecisionKind::Target, Card::Memnite),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::Memnite,
                    count: 0,
                }),
                Action::cast(P0, Card::Disenchant),
                Action::choose(P0, DecisionKind::Target, Card::Banishment),
                Action::pass(P2),
                Action::pass(P3),
                Action::pass(P0),
                Action::pass(P2),
                Action::pass(P3),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::Banishment,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P3,
                    card: Card::Memnite,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P3,
                    card: Card::SteelOverseer,
                    count: 4,
                }),
                Action::assert(Assertion::Controls {
                    player: P2,
                    card: Card::Memnite,
                    count: 5,
                }),
                Action::assert(Assertion::Controls {
                    player: P2,
                    card: Card::SteelOverseer,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::Memnite,
                    count: 5,
                }),
            ])];
}
