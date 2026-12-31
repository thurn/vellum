// Generated from the card store by `just card header`: notes go below the end marker.
//! Silence the Believers {2}{B}{B}
//! Instant
//!
//! Strive — This spell costs {2}{B} more to cast for each target beyond the first.
//! Exile any number of target creatures and all Auras attached to them.
// End of the generated card header.
// Provisional (unread 951f564aa0df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilenceTheBelievers
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{B}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::creature().range(0, u8::MAX))
            .effect(&exile(Objects::And(
                &target(),
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&target()),
                ])),
            ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("ketramose draws once for creatures and an aura exiled together")
                .interaction(&[
                    "Ketramose, the New Dawn",
                    "Holy Strength",
                    "Grizzly Bears",
                    "Silvercoat Lion",
                ])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Ketramose, the New Dawn",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Plains",
                    ],
                )
                .hand(P0, &["Silence the Believers", "Holy Strength"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Grizzly Bears", "Silvercoat Lion"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Holy Strength"),
                    Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Silence the Believers"),
                    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                    Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                    Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Grizzly Bears"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Silvercoat Lion"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some("Holy Strength"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 19,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
