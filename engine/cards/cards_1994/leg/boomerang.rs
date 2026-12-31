// Generated from the card store by `just card header`: notes go below the end marker.
//! Boomerang {U}{U}
//! Instant
//!
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 648f604fd2e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boomerang
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Misdirection moves Boomerang to another permanent")
                .interaction(&["Misdirection"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Island", "Island", "Ashcoat Bear"])
                .hand(P0, &["Boomerang"])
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
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Silvercoat Lion",
                    ],
                )
                .hand(P1, &["Misdirection"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Boomerang"),
                    Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                    Action::cast(P1, "Misdirection"),
                    Action::choose(P1, DecisionKind::Target, "Ashcoat Bear"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Boomerang"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Ashcoat Bear",
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Misdirection"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Silvercoat Lion",
                        count: 1,
                    }),
                ]),
        ];
}
