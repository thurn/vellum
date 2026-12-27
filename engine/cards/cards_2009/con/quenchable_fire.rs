// Generated from the card store by `just card header`: notes go below the end marker.
//! Quenchable Fire {3}{R}
//! Sorcery
//!
//! Quenchable Fire deals 3 damage to target player or planeswalker. It deals an additional 3 damage
//! to that player or planeswalker at the beginning of your next upkeep step unless that player or
//! that planeswalker's controller pays {U} before that step.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuenchableFire
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::step(TurnStep::Upkeep, Players::You)
                .next()
                .cancelable_by(mana("{U}")),
        )
        .effect(&Effect::DealDamage {
            to: carried_target(),
            amount: Amount::Fixed(3),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIRE: &str = Card::QuenchableFire;
    const MOUNTAINS: &[&str] = &[
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The target takes 3 more damage at the caster's next upkeep")
            .battlefield(P0, MOUNTAINS)
            .hand(P0, &[FIRE])
            .library(P0, &[Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(FIRE),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Upkeep,
                },
                Resolve,
                THEM.life(14),
            ]),
        Scenario::new("Paying {U} before that upkeep stops the additional damage")
            .battlefield(P0, MOUNTAINS)
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[FIRE])
            .library(P0, &[Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(FIRE),
                ME.targets_player(THEM),
                Resolve,
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                THEM.pays_to_stop(FIRE),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                THEM.life(17),
            ]),
        Scenario::new("The targeted planeswalker takes 3 more damage")
            .battlefield(P0, MOUNTAINS)
            .permanents(
                P1,
                &[Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 7)],
            )
            .hand(P0, &[FIRE])
            .library(P0, &[Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(FIRE),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.counters(Prop::Planeswalker, CounterKind::Loyalty, 4),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Upkeep,
                },
                Resolve,
                THEM.counters(Prop::Planeswalker, CounterKind::Loyalty, 1),
                THEM.life(20),
            ]),
        // Ends where the opponent can press either button, each naming what it stops.
        Scenario::new("One player can pay for either of two")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::Island])
            .permanents(
                P1,
                &[Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 7)],
            )
            .hand(P0, &[FIRE, FIRE])
            .library(P0, &[Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(FIRE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(FIRE),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.life(17),
                THEM.counters(Prop::Planeswalker, CounterKind::Loyalty, 4),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
            ]),
    ];
}
