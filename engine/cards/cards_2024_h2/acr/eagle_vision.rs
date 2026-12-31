// Generated from the card store by `just card header`: notes go below the end marker.
//! Eagle Vision {4}{U}
//! Sorcery
//!
//! Freerunning {1}{U} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EagleVision
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{1}{U}"),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Eagle Vision is cast for its mana cost without freerunning")
                .interaction(&[
                    "Raging Goblin",
                    "Volcanic Island",
                    "Ob Nixilis of the Black Oath",
                ])
                .seed(0)
                .format(GameFormat::Commander)
                .battlefield(
                    P0,
                    &[
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                    ],
                )
                .hand(P0, &["Raging Goblin", "Eagle Vision"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .command_zone(P0, &["Ob Nixilis of the Black Oath"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .command_zone(P1, &["Ob Nixilis of the Black Oath"])
                .actions(&[
                    Action::cast(P0, "Raging Goblin"),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, "Raging Goblin"),
                    Action::cast(P0, "Eagle Vision"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 3,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: "Volcanic Island",
                        count: 6,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: "Volcanic Island",
                        count: 0,
                    }),
                ]),
        ];
}
