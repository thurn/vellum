// Generated from the card store by `just card header`: notes go below the end marker.
//! The Spear of Bashenga {4}{W}
//! Legendary Artifact — Equipment
//!
//! When The Spear of Bashenga enters, if there is no monarch, you become the monarch.
//! Equipped creature gets +2/+2 and has vigilance.
//! Whenever equipped creature attacks the monarch, destroy target tapped nonland permanent that
//! player controls.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TheSpearOfBashenga
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::NoMonarch)
            .effect(&become_monarch(you())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo).attacking(Players::Monarch)
            },
        )
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Tapped, Filter::Not(&land())]),
            )
            .that_player_controls(),
        )
        .effect(&destroy(target())),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Spear of Bashenga taps only a monarch's untapped nonland permanent")
                .interaction(&[Card::CrownHunterHireling, Card::SolRing])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[
                        Card::TheSpearOfBashenga,
                        Card::SilvercoatLion,
                        Card::SolRing,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P1, &[Card::CrownHunterHireling])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::cast(P1, Card::CrownHunterHireling),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::activate(P0, Card::TheSpearOfBashenga, 3),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::SilvercoatLion),
                    Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::SolRing,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Mountain,
                        count: 0,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Mountain,
                        count: 5,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::SolRing,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::CrownHunterHireling,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::Mountain,
                        count: 5,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 16,
                    }),
                ]),
        ];
}
