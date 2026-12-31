//! Interactions translated from `XMage`'s combat tests.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const KIORA_THE_CRASHING_WAVE: &[Scenario] = &[
    Scenario::new("a creature attacking Kiora takes loyalty from her, not life from you")
        .interaction(&[names::GIANT_TORTOISE])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::KIORA_THE_CRASHING_WAVE])
        .battlefield(P1, &[names::GIANT_TORTOISE])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::Attacker, names::GIANT_TORTOISE),
            Action::choose(
                P1,
                DecisionKind::AttackTarget,
                names::KIORA_THE_CRASHING_WAVE,
            ),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::KIORA_THE_CRASHING_WAVE,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::GIANT_TORTOISE,
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::KIORA_THE_CRASHING_WAVE,
                kind: CounterKind::Loyalty,
                count: 1,
            }),
        ]),
    Scenario::new("an attacker deals no damage once its planeswalker is destroyed")
        .interaction(&[names::DESPARK])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::KIORA_THE_CRASHING_WAVE, names::GRIZZLY_BEARS])
        .battlefield(P1, &[names::GRIZZLY_BEARS, names::PLAINS, names::SWAMP])
        .hand(P1, &[names::DESPARK])
        .actions(&[
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::Attacker, names::GRIZZLY_BEARS),
            Action::choose(
                P1,
                DecisionKind::AttackTarget,
                names::KIORA_THE_CRASHING_WAVE,
            ),
            Action::cast(P1, names::DESPARK),
            Action::choose(P0, DecisionKind::Blocker, names::GRIZZLY_BEARS),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(names::KIORA_THE_CRASHING_WAVE),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::GRIZZLY_BEARS),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::GRIZZLY_BEARS),
                count: 1,
            }),
        ]),
];

const PRIVILEGED_POSITION: &[Scenario] =
    &[
        Scenario::new("a hexproof planeswalker can still be attacked")
            .interaction(&[names::MEMNITE, names::SORIN_SOLEMN_VISITOR])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::MEMNITE])
            .battlefield(
                P1,
                &[names::PRIVILEGED_POSITION, names::SORIN_SOLEMN_VISITOR],
            )
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::MEMNITE),
                Action::choose(P0, DecisionKind::AttackTarget, names::SORIN_SOLEMN_VISITOR),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::PRIVILEGED_POSITION,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::SORIN_SOLEMN_VISITOR,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::MEMNITE,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: names::SORIN_SOLEMN_VISITOR,
                    kind: CounterKind::Loyalty,
                    count: 3,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P1,
                        name: Some(names::SORIN_SOLEMN_VISITOR),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(5),
                        types: vellum_card::Types(64),
                        subtypes: vellum_card::Subtypes([0, 0, 256, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(64),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: None,
                    },
                }),
            ]),
    ];

const SILENT_SKIMMER: &[Scenario] =
    &[
        Scenario::new("Silent Skimmer drains when it attacks a planeswalker")
            .interaction(&[names::KIORA_THE_CRASHING_WAVE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::KIORA_THE_CRASHING_WAVE])
            .battlefield(P1, &[names::SILENT_SKIMMER])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, names::SILENT_SKIMMER),
                Action::choose(
                    P1,
                    DecisionKind::AttackTarget,
                    names::KIORA_THE_CRASHING_WAVE,
                ),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::KIORA_THE_CRASHING_WAVE,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::SILENT_SKIMMER,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::KIORA_THE_CRASHING_WAVE,
                    kind: CounterKind::Loyalty,
                    count: 2,
                }),
            ]),
    ];

const TRAP_RUNNER: &[Scenario] =
    &[
        Scenario::new("Trap Runner blocks a creature that can't be blocked")
            .interaction(&[names::SLITHER_BLADE, names::SOMBERWALD_ALPHA])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SLITHER_BLADE, names::SOMBERWALD_ALPHA])
            .battlefield(P1, &[names::TRAP_RUNNER])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, names::SLITHER_BLADE),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::activate(P1, names::TRAP_RUNNER, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::SLITHER_BLADE,
                    token: false,
                    power: 2,
                    toughness: 3,
                }),
            ]),
    ];

const MOGG_FLUNKIES: &[Scenario] = &[Scenario::new("Mogg Flunkies blocks beside Ember Beast")
    .interaction(&[names::EMBER_BEAST, names::ELITE_VANGUARD])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::MOGG_FLUNKIES, names::EMBER_BEAST])
    .battlefield(P1, &[names::ELITE_VANGUARD])
    .actions(&[
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::choose(P1, DecisionKind::Attacker, names::ELITE_VANGUARD),
        Action::choose(P0, DecisionKind::Blocker, names::MOGG_FLUNKIES),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
    ])];

const ECHOING_ASSAULT: &[Scenario] =
    &[
        Scenario::new("Echoing Assault's copy attacks the player its original attacks")
            .interaction(&[names::JACE_BELEREN])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::ECHOING_ASSAULT, names::GRIZZLY_BEARS])
            .battlefield(P1, &[names::JACE_BELEREN])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::DefendingPlayer),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::GRIZZLY_BEARS,
                    count: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: names::JACE_BELEREN,
                    kind: CounterKind::Loyalty,
                    count: 3,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];

const CURSE_OF_HOSPITALITY: &[Scenario] =
    &[
        Scenario::new("one attacker destroys a planeswalker while another hits its controller")
            .interaction(&[
                names::ADAPTIVE_SNAPJAW,
                names::JACE_MEMORY_ADEPT,
                names::ALPHA_MYR,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::GRIZZLY_BEARS,
                    names::ADAPTIVE_SNAPJAW,
                ],
            )
            .hand(P0, &[names::CURSE_OF_HOSPITALITY])
            .battlefield(P1, &[names::JACE_MEMORY_ADEPT, names::ALPHA_MYR])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::CURSE_OF_HOSPITALITY),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::choose(P0, DecisionKind::Attacker, names::ADAPTIVE_SNAPJAW),
                Action::choose(P0, DecisionKind::AttackTarget, names::JACE_MEMORY_ADEPT),
                Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::DefendingPlayer),
                Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::JACE_MEMORY_ADEPT),
                    count: 1,
                }),
            ]),
    ];

const AGATE_BLADE_ASSASSIN: &[Scenario] =
    &[
        Scenario::new("an attack trigger resolves after its attacker is exiled")
            .interaction(&[names::SWORDS_TO_PLOWSHARES])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::AGATE_BLADE_ASSASSIN, names::PLAINS])
            .hand(P0, &[names::SWORDS_TO_PLOWSHARES])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::AGATE_BLADE_ASSASSIN),
                Action::cast(P0, names::SWORDS_TO_PLOWSHARES),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::KIORA_THE_CRASHING_WAVE, KIORA_THE_CRASHING_WAVE),
    (names::PRIVILEGED_POSITION, PRIVILEGED_POSITION),
    (names::SILENT_SKIMMER, SILENT_SKIMMER),
    (names::TRAP_RUNNER, TRAP_RUNNER),
    (names::MOGG_FLUNKIES, MOGG_FLUNKIES),
    (names::ECHOING_ASSAULT, ECHOING_ASSAULT),
    (names::CURSE_OF_HOSPITALITY, CURSE_OF_HOSPITALITY),
    (names::AGATE_BLADE_ASSASSIN, AGATE_BLADE_ASSASSIN),
];
