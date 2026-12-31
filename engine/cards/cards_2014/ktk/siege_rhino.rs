// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Rhino {1}{W}{B}{G}
//! Creature — Rhino, 4/5
//!
//! Trample
//! When this creature enters, each opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (unread 8f0cc616bb75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SiegeRhino
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        lose_life(each_opponent(), 3),
        gain_life(you(), 3),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Culling Scales cannot target the hexproof permanent with the lowest mana value",
    )
    .interaction(&["Culling Scales"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Culling Scales"])
    .library(
        P0,
        &[
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island",
        ],
    )
    .battlefield(P1, &["Bassara Tower Archer", "Siege Rhino"])
    .library(
        P1,
        &[
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island",
        ],
    )
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P1,
            card: "Bassara Tower Archer",
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Culling Scales",
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: "Siege Rhino",
            count: 1,
        }),
    ])];
}
