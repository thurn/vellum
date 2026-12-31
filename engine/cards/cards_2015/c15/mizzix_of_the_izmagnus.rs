// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzix of the Izmagnus {2}{U}{R}
//! Legendary Creature — Goblin Wizard, 2/2
//!
//! Whenever you cast an instant or sorcery spell with mana value greater than the number of
//! experience counters you have, you get an experience counter.
//! Instant and sorcery spells you cast cost {1} less to cast for each experience counter you have.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXPERIENCE: Amount = Amount::PlayerCounters(Players::You, CounterKind::Experience);

pub static CARD: CardDef = Printed::MizzixOfTheIzmagnus
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::MoreThan,
                    StatValue::Amount(&EXPERIENCE),
                ),
            ]),
        ))
        .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::LessBy(&EXPERIENCE),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("testspellsfixedcost")
            .titled("each experience counter from Mizzix reduces a later, larger instant")
            .interaction(&["Incinerate", "Lightning Bolt"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Mountain", "Mountain", "Mizzix of the Izmagnus"])
            .hand(P0, &["Lightning Bolt", "Incinerate"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::cast(P0, "Incinerate"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Incinerate"),
                    count: 1,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P0,
                    kind: CounterKind::Experience,
                    count: 2,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 14,
                }),
            ]),
        Scenario::new("testspellsbuybackcost")
            .titled("Mizzix's reduction applies to a spell cast with buyback")
            .interaction(&["Lightning Bolt", "Seething Anger"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mizzix of the Izmagnus",
                ],
            )
            .hand(P0, &["Lightning Bolt", "Seething Anger"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::Cast {
                    player: P0,
                    card: "Seething Anger",
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Seething Anger"),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Mizzix of the Izmagnus",
                    token: false,
                    power: 5,
                    toughness: 2,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P0,
                    kind: CounterKind::Experience,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];
}
