// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of Vertebrae {1}
//! Artifact
//!
//! {T}: Mill a card.
//! {2}, {T}, Exile this artifact: Shuffle up to five target cards from your graveyard into your
//! library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::WandOfVertebrae
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&mill(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::EXILE]))
            .target(&TargetSpec::up_to(
                5,
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&shuffle_into(you(), target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("wand of vertebrae shuffles a chosen card back from the graveyard")
                .interaction(&["Lava Coil"])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Wand of Vertebrae", "Mountain", "Mountain"])
                .graveyard(
                    P0,
                    &[
                        "Lava Coil",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                        "Grizzly Bears",
                    ],
                )
                .library(P0, &["Island"; 20])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, "Wand of Vertebrae", 1),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Action::choose(P0, DecisionKind::Target, "Lava Coil"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some("Wand of Vertebrae"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Lava Coil"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Library,
                        card: Some("Lava Coil"),
                        count: 1,
                    }),
                ]),
        ];
}
