// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Purge {2}{B}{R}
//! Sorcery
//!
//! This spell costs 3 life more to cast for each target.
//! Destroy any number of target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianPurge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LifePerTarget(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec {
                count: u8::MAX,
                optional: true,
                ..TargetSpec::creature()
            })
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a countered Phyrexian Purge has still cost its life")
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Swamp", "Mountain", "Mountain"])
            .hand(P0, &["Phyrexian Purge"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Island", "Island", "Memnite", "Hill Giant"])
            .hand(P1, &["Counterspell"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Phyrexian Purge"),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                Action::choose(P0, DecisionKind::Target, "Memnite"),
                Action::cast(P1, "Counterspell"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Phyrexian Purge"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Counterspell"),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Memnite",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Hill Giant",
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 14,
                }),
            ]),
        Scenario::new("Phyrexian Purge costs life for a target that Unsummon returns")
            .interaction(&[Card::Unsummon])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Swamp", "Mountain", "Mountain"])
            .hand(P0, &["Phyrexian Purge"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Island", "Memnite", "Hill Giant"])
            .hand(P1, &["Unsummon"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Phyrexian Purge"),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                Action::choose(P0, DecisionKind::Target, "Memnite"),
                Action::cast(P1, "Unsummon"),
                Action::choose(P1, DecisionKind::Target, "Hill Giant"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Phyrexian Purge"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Unsummon"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Memnite"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some("Hill Giant"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 14,
                }),
            ]),
    ];
}
