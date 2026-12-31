// Generated from the card store by `just card header`: notes go below the end marker.
//! Juxtapose {3}{U}
//! Sorcery
//!
//! You and target player exchange control of the creature you each control with the greatest mana
//! value. Then exchange control of artifacts the same way. If two or more permanents a player
//! controls are tied for greatest, their controller chooses one of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn greatest(kind: Types) -> Filter {
    Filter::GreatestOfController(Stat::ManaValue, kind)
}

const YOUR_CREATURE: Filter = Filter::All(&[creature(), greatest(Types::CREATURE)]);
const YOUR_ARTIFACT: Filter =
    Filter::All(&[Filter::Types(Types::ARTIFACT), greatest(Types::ARTIFACT)]);

// Each player breaks a tie among their own, and then the two chosen are exchanged. A player with
// none leaves nothing to exchange.
pub static CARD: CardDef = Printed::Juxtapose
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose(
                you(),
                permanents_controlled_by(&Players::You, YOUR_CREATURE),
                Prompt::new(Purpose::Choose).most(1),
            ),
            for_each_object(
                those(),
                &sequence(&[
                    choose(
                        target_player(),
                        permanents_controlled_by(&target_player(), YOUR_CREATURE),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exchange_control(Objects::Each, those()),
                ]),
            ),
            choose(
                you(),
                permanents_controlled_by(&Players::You, YOUR_ARTIFACT),
                Prompt::new(Purpose::Choose).most(1),
            ),
            for_each_object(
                those(),
                &sequence(&[
                    choose(
                        target_player(),
                        permanents_controlled_by(&target_player(), YOUR_ARTIFACT),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exchange_control(Objects::Each, those()),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Juxtapose exchanges a creature with shroud, which it doesn't target")
            .interaction(&[Card::ArgothianEnchantress])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::CentaurCourser,
                ],
            )
            .hand(P0, &[Card::Juxtapose])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::GrizzlyBears, Card::ArgothianEnchantress])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Juxtapose),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::choose(P1, DecisionKind::ChooseObject, Card::ArgothianEnchantress),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ArgothianEnchantress,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::CentaurCourser,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::GrizzlyBears,
                    count: 1,
                }),
            ]),
        Scenario::new("Juxtapose exchanges the greatest creature and then the greatest artifact")
            .interaction(&[
                Card::AnkhOfMishra,
                Card::IcyManipulator,
                Card::JayemdaeTome,
                Card::LlanowarElves,
                Card::Millstone,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::GrizzlyBears,
                    Card::Watchwolf,
                    Card::Millstone,
                    Card::AnkhOfMishra,
                ],
            )
            .hand(P0, &[Card::Juxtapose])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::GrayOgre,
                    Card::CentaurCourser,
                    Card::LlanowarElves,
                    Card::IcyManipulator,
                    Card::JayemdaeTome,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Juxtapose),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::ChooseObject, Card::Watchwolf),
                Action::choose(P1, DecisionKind::ChooseObject, Card::GrayOgre),
                Action::choose(P0, DecisionKind::ChooseObject, Card::Millstone),
                Action::choose(P1, DecisionKind::ChooseObject, Card::JayemdaeTome),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GrayOgre,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::Watchwolf,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::JayemdaeTome,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::Millstone,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GrizzlyBears,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AnkhOfMishra,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::CentaurCourser,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::LlanowarElves,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::IcyManipulator,
                    count: 1,
                }),
            ]),
    ];
}
