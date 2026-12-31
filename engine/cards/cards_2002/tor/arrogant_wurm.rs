// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrogant Wurm {3}{G}{G}
//! Creature — Wurm, 4/4
//!
//! Trample
//! Madness {2}{G} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrogantWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Discarding Arrogant Wurm lets it be cast for its madness cost")
                .interaction(&["Raven's Crime"])
                .seed(0)
                .battlefield(P0, &["Forest", "Forest", "Forest", "Swamp"])
                .hand(P0, &["Arrogant Wurm", "Raven's Crime"])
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
                    Action::cast(P0, "Raven's Crime"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Arrogant Wurm",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Raven's Crime"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
                    }),
                ]),
        ];
}
