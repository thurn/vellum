// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Bolt {R}
//! Instant
//!
//! Lightning Bolt deals 3 damage to any target.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Binding Agony stays quiet for noncombat damage to another creature")
            .interaction(&["Badlands", "Binding Agony"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Badlands", "Badlands", "Badlands"])
            .hand(P0, &["Binding Agony", "Lightning Bolt"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &["Grizzly Bears"])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::cast(P0, "Binding Agony"),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Grizzly Bears"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
        Scenario::new("War Elemental grows from noncombat damage to an opponent")
            .interaction(&["War Elemental"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["War Elemental", "Mountain"])
            .hand(P0, &["Lightning Bolt"])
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
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "War Elemental",
                    kind: CounterKind::PlusOne,
                    count: 3,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
        Scenario::new("Cho-Arrim Alchemist turns a prevented Bolt into life")
            .interaction(&["Cho-Arrim Alchemist"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Cho-Arrim Alchemist", "Plains", "Plains", "Plains"])
            .hand(P0, &["Lightning Bolt"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &["Goblin Piker"])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::activate(P0, "Cho-Arrim Alchemist", 0),
                Action::choose(P0, DecisionKind::ChooseObject, "Goblin Piker"),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, "Goblin Piker"),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
            ]),
        Scenario::new("Flying Drone costs less after another flyer entered")
            .interaction(&["Flying Drone"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Flying Drone"])
            .hand(P0, &["Ornithopter"])
            .library(P0, &["Lightning Bolt"])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::ActivationAvailable {
                    player: P0,
                    card: "Flying Drone",
                    available: false,
                }),
                Action::cast(P0, "Ornithopter"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::ActivationAvailable {
                    player: P0,
                    card: "Flying Drone",
                    available: true,
                }),
                Action::activate(P0, "Flying Drone", 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Flying Drone",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
            ]),
        Scenario::new("Heart-Shaped Herb prevents one damage from an opponent's Bolt")
            .interaction(&["Heart-Shaped Herb"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Heart-Shaped Herb"])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &["Mountain"])
            .hand(P1, &["Lightning Bolt"])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, "Lightning Bolt"),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
            ]),
        Scenario::new("Lady Loki ignores a turn's second spell she did not see begin")
            .interaction(&["Lady Loki, Agent of Chaos"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain",
                    "Mountain", "Mountain",
                ],
            )
            .hand(
                P0,
                &[
                    "Lady Loki, Agent of Chaos",
                    "Lightning Bolt",
                    "Lightning Bolt",
                ],
            )
            .library(P0, &["Memnite"])
            .actions(&[
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::cast(P0, "Lady Loki, Agent of Chaos"),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Lady Loki, Agent of Chaos",
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 14,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 2,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Library,
                    card: Some("Memnite"),
                    count: 1,
                }),
            ]),
        Scenario::new("Panther Habit protects only the creature wearing it")
            .interaction(&["Panther Habit"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Panther Habit",
                    "Silvercoat Lion",
                    "Grizzly Bears",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                ],
            )
            .hand(P0, &["Lightning Bolt"])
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
                Action::activate(P0, "Panther Habit", 1),
                Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Grizzly Bears"),
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Silvercoat Lion",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];
}
