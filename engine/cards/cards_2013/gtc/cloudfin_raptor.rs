// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudfin Raptor {U}
//! Creature — Bird Mutant, 0/1
//!
//! Flying
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudfinRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::evolve()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A larger creature entering evolves Cloudfin Raptor")
                .interaction(&["Mindeye Drake"])
                .seed(0)
                .battlefield(
                    P0,
                    &[
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Cloudfin Raptor",
                    ],
                )
                .hand(P0, &["Mindeye Drake"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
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
                    Action::cast(P0, "Mindeye Drake"),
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
                        player: P0,
                        card: "Cloudfin Raptor",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Mindeye Drake",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Cloudfin Raptor",
                        token: false,
                        power: 1,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Mindeye Drake",
                        token: false,
                        power: 2,
                        toughness: 5,
                    }),
                ]),
        ];
}
