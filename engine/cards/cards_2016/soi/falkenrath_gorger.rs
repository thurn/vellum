// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Gorger {R}
//! Creature — Vampire Berserker, 2/1
//!
//! Each Vampire creature card you own that isn't on the battlefield has madness. The madness cost
//! is equal to its mana cost. (If you discard a card with madness, discard it into exile. When you
//! do, cast it for its madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathGorger
    .abilities(&[Ability::rule_change(&RuleChange::cards_have_madness(
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vampire),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Falkenrath Gorger gives a discarded Vampire madness")
                .interaction(&["Haunting Hymn", "Vampire Aristocrat"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Swamp", "Swamp", "Swamp", "Falkenrath Gorger"])
                .hand(P0, &["Vampire Aristocrat"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp"])
                .hand(P1, &["Haunting Hymn"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::cast(P1, "Haunting Hymn"),
                    Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Vampire Aristocrat",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Haunting Hymn"),
                        count: 1,
                    }),
                ]),
        ];
}
