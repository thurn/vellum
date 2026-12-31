// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield Broker {3}{U}{U}
//! Creature — Octopus Advisor, 3/4
//!
//! When this creature enters, put a shield counter on target noncommander creature you don't
//! control. You gain control of that creature for as long as it has a shield counter on it. (If it
//! would be dealt damage or destroyed, remove a shield counter from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldBroker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
                Filter::Not(&Filter::Commander),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Shield, 1),
            modify(
                target(),
                &[Modification::Control],
                Duration::WhileAffectedHas(CounterKind::Shield),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop]).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Shield Broker cannot take an opponent's commander")
                .interaction(&[Card::IsamaruHoundOfKonda, Card::RograkhSonOfRohgahh])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .seats(4)
                .format(GameFormat::Commander)
                .life(P0, 20)
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::ShieldBroker])
                .library(P0, &[Card::Island; 20])
                .command_zone(P0, &[Card::IsamaruHoundOfKonda])
                .life(P1, 20)
                .library(P1, &[Card::Island; 20])
                .command_zone(P1, &[Card::RograkhSonOfRohgahh])
                .life(P2, 20)
                .library(P2, &[Card::Island; 20])
                .command_zone(P2, &[Card::IsamaruHoundOfKonda])
                .life(P3, 20)
                .library(P3, &[Card::Island; 20])
                .command_zone(P3, &[Card::IsamaruHoundOfKonda])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P1, Card::RograkhSonOfRohgahh),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P2),
                    Action::pass(P2),
                    Action::pass(P3),
                    Action::pass(P3),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::ShieldBroker),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 5,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P1,
                        card: Card::RograkhSonOfRohgahh,
                        kind: CounterKind::Shield,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::RograkhSonOfRohgahh,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::RograkhSonOfRohgahh,
                        count: 1,
                    }),
                ]),
        ];
}
