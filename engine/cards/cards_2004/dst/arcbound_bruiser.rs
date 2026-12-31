// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcbound Bruiser {5}
//! Artifact Creature — Golem, 0/0
//!
//! Modular 3 (This creature enters with three +1/+1 counters on it. When it dies, you may put its
//! +1/+1 counters on target artifact creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcboundBruiser
    .abilities(&[Ability::modular(3), Ability::modular_dies()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Modular creatures enter with their counters")
            .interaction(&["Arcbound Hybrid"])
            .seed(0)
            .battlefield(
                P0,
                &[
                    "Forest", "Forest", "Forest", "Forest", "Forest", "Swamp", "Swamp", "Swamp",
                    "Swamp",
                ],
            )
            .hand(P0, &["Arcbound Bruiser", "Arcbound Hybrid"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::cast(P0, "Arcbound Bruiser"),
                Action::cast(P0, "Arcbound Hybrid"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Arcbound Bruiser",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Arcbound Hybrid",
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Arcbound Bruiser",
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Arcbound Hybrid",
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
            ])];
}
