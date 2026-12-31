// Generated from the card store by `just card header`: notes go below the end marker.
//! Oathkeeper, Takeno's Daisho {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +3/+1.
//! Whenever equipped creature dies, return that card to the battlefield under your control if it's
//! a Samurai card.
//! When Oathkeeper is put into a graveyard from the battlefield, exile equipped creature.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::OathkeeperTakenosDaisho
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::AttachedTo) }).effect(
            &if_then(
                Condition::Is(
                    Objects::TriggeredOnIn(Zone::Graveyard),
                    Filter::Subtype(Subtype::Samurai),
                ),
                &put_onto_battlefield(&onto_battlefield_under(that_card(), you())),
            ),
        ),
        Ability::triggered(&Trigger::DIES).effect(&exile(Objects::AttachedTo)),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Oathkeeper returns the equipped Samurai that Path of Peace destroys")
            .interaction(&[Card::DevotedRetainer, Card::PathOfPeace])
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
                    Card::OathkeeperTakenosDaisho,
                    Card::DevotedRetainer,
                ],
            )
            .hand(P0, &[Card::PathOfPeace])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::OathkeeperTakenosDaisho, 3),
                Action::cast(P0, Card::PathOfPeace),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::DevotedRetainer,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 24,
                }),
            ]),
        Scenario::new(
            "Oathkeeper exiles the equipped creature when Lucky Offering destroys the Daisho",
        )
        .interaction(&[Card::DevotedRetainer, Card::LuckyOffering])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::OathkeeperTakenosDaisho,
                Card::DevotedRetainer,
            ],
        )
        .hand(P0, &[Card::LuckyOffering])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P0, Card::OathkeeperTakenosDaisho, 3),
            Action::cast(P0, Card::LuckyOffering),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::DevotedRetainer),
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 23,
            }),
        ]),
    ];
}
