// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakshasa's Secret {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards. You mill two cards.
// End of the generated card header.
// Provisional (unread 39db5a5bc019, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakshasasSecret
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[discard(target_player(), 2), mill(you(), 2)]))])
    .wordings(&[Wording::of(0).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rakshasa's Secret makes the targeted opponent discard two cards")
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Swamp", "Swamp", "Swamp"])
                .hand(P0, &["Rakshasa's Secret"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .hand(
                    P1,
                    &[
                        "Silvercoat Lion",
                        "Silvercoat Lion",
                        "Ashcoat Bear",
                        "Ashcoat Bear",
                        "Ashcoat Bear",
                        "Ashcoat Bear",
                        "Ashcoat Bear",
                    ],
                )
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::cast(P0, "Rakshasa's Secret"),
                    Action::choose(P1, DecisionKind::ChooseObject, "Silvercoat Lion"),
                    Action::choose(P1, DecisionKind::ChooseObject, "Silvercoat Lion"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Silvercoat Lion"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Ashcoat Bear"),
                        count: 5,
                    }),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                ]),
        ];
}
