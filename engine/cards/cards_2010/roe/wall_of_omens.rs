// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Omens {1}{W}
//! Creature — Wall, 0/4
//!
//! Defender
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread affdb7cf79f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfOmens
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an unblocked Rogue keeps its damage past Wall of Omens")
                .interaction(&["Stinkdrinker Bandit", "Agent of Horizons"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Agent of Horizons",
                        "Amphin Cutthroat",
                        "Bronze Sable",
                        "Stinkdrinker Bandit",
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
                .battlefield(P1, &["Wall of Omens"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, "Agent of Horizons"),
                    Action::choose(P0, DecisionKind::Attacker, "Amphin Cutthroat"),
                    Action::choose(P0, DecisionKind::Attacker, "Stinkdrinker Bandit"),
                    Action::choose(P0, DecisionKind::Attacker, "Bronze Sable"),
                    Action::choose(P1, DecisionKind::Blocker, "Wall of Omens"),
                    Action::choose(P1, DecisionKind::BlockTarget, "Stinkdrinker Bandit"),
                    Action::choose(P0, DecisionKind::TriggerOrder, "Stinkdrinker Bandit"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Stinkdrinker Bandit",
                        token: false,
                        power: 2,
                        toughness: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Agent of Horizons",
                        token: false,
                        power: 5,
                        toughness: 3,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Amphin Cutthroat",
                        token: false,
                        power: 4,
                        toughness: 5,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Bronze Sable",
                        token: false,
                        power: 2,
                        toughness: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Wall of Omens",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Wall of Omens",
                        token: false,
                        power: 0,
                        toughness: 4,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 9,
                    }),
                ]),
        ];
}
