// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Barbs {1}{R}
//! Creature — Lizard Bard, 2/1
//!
//! Menace
//! Whenever one or more opponents are dealt noncombat damage, creatures you control get +1/+0 until
//! end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Dealing;

const DAMAGED: Trigger = Trigger::player_dealt(Players::EachOpponent, Dealing::Noncombat).batched();

pub static CARD: CardDef = Printed::MasterOfBarbs
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&DAMAGED).effect(&modify(
        permanents(creature_you_control()),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::MasterOfBarbs;
    const RIFT: &str = Card::FlameRift;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // One instruction damages both opponents, so the ability triggers once, for +1/+0.
        Scenario::setup()
            .titled("two opponents dealt noncombat damage together trigger Master of Barbs once")
            .seats(3)
            .interaction(&[RIFT])
            .battlefield(P0, &[SELF, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[RIFT])
            .actions(&[
                ME.casts(RIFT),
                Resolve,
                THEM.life(16),
                Player(P2).life(16),
                stack(1),
                Resolve,
                ME.pt(SELF, 3, 1),
            ]),
        Scenario::new("Master of Barbs ignores damage dealt to its own controller")
            .interaction(&[Card::Shock])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .seats(4)
            .battlefield(
                P0,
                &[
                    Card::MasterOfBarbs,
                    Card::SilvercoatLion,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Shock])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .library(P2, &[Card::Island; 20])
            .library(P3, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Shock),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::MasterOfBarbs,
                    token: false,
                    power: 2,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SilvercoatLion,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
            ]),
        Scenario::new("Master of Barbs triggers on damage from an opponent's source")
            .interaction(&[Card::ProdigalPyromancer])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .seats(4)
            .battlefield(
                P0,
                &[
                    Card::MasterOfBarbs,
                    Card::SilvercoatLion,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .library(P2, &[Card::Island; 20])
            .battlefield(P3, &[Card::ProdigalPyromancer])
            .library(P3, &[Card::Island; 20])
            .actions(&[
                Action::pass(P3),
                Action::pass(P3),
                Action::pass(P0),
                Action::activate(P3, Card::ProdigalPyromancer, 0),
                Action::answer(P3, DecisionKind::Target, Pick::Player { player: P2 }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P2,
                    life: 19,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::MasterOfBarbs,
                    token: false,
                    power: 3,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SilvercoatLion,
                    token: false,
                    power: 3,
                    toughness: 2,
                }),
            ]),
    ];
}
