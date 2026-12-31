// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Stone {2}
//! Artifact
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 171e30aa3a06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindStone
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Spear of Bashenga ignores an attack on the monarch's planeswalker")
                .interaction(&[
                    "The Spear of Bashenga",
                    "Crown-Hunter Hireling",
                    "Chandra Ablaze",
                ])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "The Spear of Bashenga",
                        "Silvercoat Lion",
                        "Plains",
                        "Plains",
                    ],
                )
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(
                    P1,
                    &[
                        "Mountain",
                        "Mountain",
                        "Mountain",
                        "Mountain",
                        "Mind Stone",
                        "Chandra Ablaze",
                    ],
                )
                .hand(P1, &["Crown-Hunter Hireling"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, "Crown-Hunter Hireling"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::activate(P0, "The Spear of Bashenga", 3),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, "Silvercoat Lion"),
                    Action::choose(P0, DecisionKind::AttackTarget, "Chandra Ablaze"),
                    Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Mind Stone",
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P1,
                        card: "Chandra Ablaze",
                        kind: CounterKind::Loyalty,
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                ]),
        ];
}
