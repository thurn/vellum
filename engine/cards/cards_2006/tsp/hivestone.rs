// Generated from the card store by `just card header`: notes go below the end marker.
//! Hivestone {2}
//! Artifact
//!
//! Creatures you control are Slivers in addition to their other creature types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hivestone
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddSubtype(Subtype::Sliver)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hivestone's new Sliver gets Muscle Sliver's bonus")
                .interaction(&[Card::MuscleSliver])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::MuscleSliver,
                    ],
                )
                .hand(P0, &["Grizzly Bears", Card::Hivestone])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &["Runeclaw Bear"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, "Grizzly Bears"),
                    Action::cast(P0, Card::Hivestone),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Hivestone,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Grizzly Bears",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Grizzly Bears",
                        token: false,
                        power: 3,
                        toughness: 3,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Runeclaw Bear",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                ]),
        ];
}
