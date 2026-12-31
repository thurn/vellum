// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll of Isildur {2}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Gain control of up to one target artifact for as long as you control this Saga. The Ring
//! tempts you.
//! II — Tap up to two target creatures. Put a stun counter on each of them.
//! III — Draw a card for each tapped creature target opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrollOfIsildur
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
                ring_tempts(you()),
            ])),
        Ability::chapter(2)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                )),
            }),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scroll of Isildur takes control of an opponent's artifact")
                .interaction(&[Card::SymbioticDeployment])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::SymbioticDeployment,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::ScrollOfIsildur])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Memnite, Card::GrizzlyBears, "Bear Cub"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::ScrollOfIsildur),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                    Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                    Action::choose(P0, DecisionKind::Target, "Bear Cub"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::Upkeep,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
