// Generated from the card store by `just card header`: notes go below the end marker.
//! Clever Impersonator {2}{U}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any nonland permanent on the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleverImpersonator
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &nonland(),
        None,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A board wipe leaves only the persist creature, not the copy of it")
                .interaction(&["Glen Elendra Archmage", "Supreme Verdict"])
                .seed(0)
                .battlefield(P0, &["Island", "Island", "Island", "Island"])
                .hand(P0, &["Clever Impersonator"])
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
                        "Glen Elendra Archmage",
                        "Plains",
                        "Plains",
                        "Island",
                        "Island",
                    ],
                )
                .hand(P1, &["Supreme Verdict"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::cast(P0, "Clever Impersonator"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Glen Elendra Archmage"),
                    Action::cast(P1, "Supreme Verdict"),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Glen Elendra Archmage",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Glen Elendra Archmage",
                        token: false,
                        power: 1,
                        toughness: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Clever Impersonator"),
                        count: 1,
                    }),
                ]),
        ];
}
