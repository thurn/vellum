// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Disappearance {5}{W}
//! Sorcery
//!
//! Exile all nonland permanents target player controls. Return the exiled cards to the battlefield
//! under their owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenDisappearance
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                exile(permanents_controlled_by(
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                )),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISAPPEARANCE: &str = Card::SuddenDisappearance;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sudden Disappearance exiles only the targeted player's nonlands")
            .hand(P0, &[DISAPPEARANCE])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(DISAPPEARANCE),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
                ME.controls(Card::Plains, 6),
            ]),
        Scenario::new(
            "Sudden Disappearance exiles all of the targeted player's nonland permanents",
        )
        .interaction(&[Card::AirElemental, Card::AltarOfTheLost])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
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
        .hand(P0, &[Card::SuddenDisappearance])
        .library(P0, &[Card::Island; 20])
        .battlefield(
            P1,
            &[
                Card::AirElemental,
                Card::HornedTurtle,
                Card::HornedTurtle,
                Card::HornedTurtle,
                Card::HornedTurtle,
                Card::AltarOfTheLost,
            ],
        )
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, Card::SuddenDisappearance),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::AirElemental,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::HornedTurtle,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: Card::AltarOfTheLost,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::AirElemental),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(Card::AirElemental),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::HornedTurtle),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(Card::HornedTurtle),
                count: 4,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::AltarOfTheLost),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(Card::AltarOfTheLost),
                count: 1,
            }),
        ]),
    ];
}
