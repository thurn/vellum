//! Interactions translated from `XMage`'s trigger tests: becoming a target, blocking and damage sent back.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const ASHENMOOR_LIEGE: &[Scenario] =
    &[
        Scenario::new("Ashenmoor Liege makes the opponent who enchants it lose 4 life")
            .interaction(&[names::CLAUSTROPHOBIA])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .hand(P0, &[names::CLAUSTROPHOBIA])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::ASHENMOOR_LIEGE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::CLAUSTROPHOBIA),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 16,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::CLAUSTROPHOBIA,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::ASHENMOOR_LIEGE,
                    token: false,
                    power: 4,
                    toughness: 1,
                }),
            ]),
    ];

const CLOUD_COVER: &[Scenario] =
    &[
        Scenario::new("Cloud Cover returns Omega Myr when an opponent's ping targets it")
            .interaction(&[names::CUNNING_SPARKMAGE, names::OMEGA_MYR])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::CLOUD_COVER, names::OMEGA_MYR])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::CUNNING_SPARKMAGE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P1, names::CUNNING_SPARKMAGE, 0),
                Action::choose(P1, DecisionKind::Target, names::OMEGA_MYR),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::OMEGA_MYR),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::CUNNING_SPARKMAGE,
                    count: 1,
                }),
            ]),
    ];

const BATTLE_MAMMOTH: &[Scenario] = &[
    Scenario::new("Battle Mammoth draws once for each of two permanents an opponent targets")
        .interaction(&[names::COMMON_BOND, names::RUNECLAW_BEAR, names::SAVANNAH])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::BATTLE_MAMMOTH, names::RUNECLAW_BEAR])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::SAVANNAH, names::SAVANNAH, names::SAVANNAH])
        .hand(P1, &[names::COMMON_BOND])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P1, names::COMMON_BOND),
            Action::choose(P1, DecisionKind::Target, names::RUNECLAW_BEAR),
            Action::choose(P1, DecisionKind::Target, names::RUNECLAW_BEAR),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::COMMON_BOND),
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::RUNECLAW_BEAR,
                token: false,
                power: 4,
                toughness: 4,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
        ]),
    Scenario::new("Battle Mammoth draws again each time Shapers of Nature targets the creature")
        .interaction(&[names::RUNECLAW_BEAR, names::SHAPERS_OF_NATURE])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::BATTLE_MAMMOTH, names::RUNECLAW_BEAR])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(
            P1,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::SHAPERS_OF_NATURE,
            ],
        )
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P1, names::SHAPERS_OF_NATURE, 0),
            Action::choose(P1, DecisionKind::Target, names::RUNECLAW_BEAR),
            Action::activate(P1, names::SHAPERS_OF_NATURE, 0),
            Action::choose(P1, DecisionKind::Target, names::RUNECLAW_BEAR),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::RUNECLAW_BEAR,
                token: false,
                power: 4,
                toughness: 4,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 2,
            }),
        ]),
];

const ANGELIC_CUB: &[Scenario] =
    &[
        Scenario::new("Angelic Cub untaps into a flier only once though targeted twice")
            .interaction(&[names::COMMON_BOND, names::SAVANNAH])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::ANGELIC_CUB,
                    names::SAVANNAH,
                    names::SAVANNAH,
                    names::SAVANNAH,
                ],
            )
            .hand(P0, &[names::COMMON_BOND])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::COMMON_BOND),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::ANGELIC_CUB,
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::ANGELIC_CUB),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            4_398_046_511_104,
                            67_108_864,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(256),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((4, 4)),
                    },
                }),
            ]),
    ];

const NOBLE_STAND: &[Scenario] =
    &[
        Scenario::new("Noble Stand gains 2 life once for each creature Palace Guard blocks")
            .interaction(&[names::PALACE_GUARD, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::NOBLE_STAND, names::GRIZZLY_BEARS])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[
                    names::SILVERCOAT_LION,
                    names::NOBLE_STAND,
                    names::PALACE_GUARD,
                ],
            )
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
                Action::choose(P1, DecisionKind::Blocker, names::PALACE_GUARD),
                Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, names::SILVERCOAT_LION),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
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
                    life: 22,
                }),
            ]),
    ];

const BLOODBOND_MARCH: &[Scenario] = &[
    Scenario::new("Bloodbond March returns both players' copies of the creature spell cast")
            .interaction(&[names::ELVISH_MYSTIC, names::TAIGA])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::BLOODBOND_MARCH, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA])
        .hand(P0, &[names::ELVISH_MYSTIC])
        .graveyard(P0, &[names::ELVISH_MYSTIC, names::ELVISH_MYSTIC])
        .library(P0, &[names::ISLAND; 20])
        .graveyard(P1, &[names::ELVISH_MYSTIC, names::ELVISH_MYSTIC])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
            Action::cast(P0, names::ELVISH_MYSTIC),
            Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
            Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(names::ELVISH_MYSTIC), count: 0 }),
            Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(names::ELVISH_MYSTIC), count: 0 }),
            Action::assert(Assertion::Controls { player: P0, card: names::ELVISH_MYSTIC, count: 3 }),
            Action::assert(Assertion::Controls { player: P1, card: names::ELVISH_MYSTIC, count: 2 }),
        ]),
    Scenario::new("Bloodbond March returns the other copies but leaves Griselbrand's controller's other cards")
            .interaction(&[names::ELVISH_MYSTIC, names::GRISELBRAND, names::TAIGA])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::BLOODBOND_MARCH, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA])
        .hand(P0, &[names::ELVISH_MYSTIC])
        .graveyard(P0, &[names::ELVISH_MYSTIC, names::ELVISH_MYSTIC, names::SWAMP, names::SWAMP, names::SWAMP])
        .library(P0, &[names::ISLAND; 20])
        .graveyard(P1, &[names::ELVISH_MYSTIC, names::ELVISH_MYSTIC, names::GRISELBRAND, names::GRISELBRAND])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
            Action::cast(P0, names::ELVISH_MYSTIC),
            Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
            Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(names::ELVISH_MYSTIC), count: 0 }),
            Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(names::ELVISH_MYSTIC), count: 0 }),
            Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: None, count: 3 }),
            Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: None, count: 2 }),
            Action::assert(Assertion::Controls { player: P0, card: names::ELVISH_MYSTIC, count: 3 }),
            Action::assert(Assertion::Controls { player: P1, card: names::ELVISH_MYSTIC, count: 2 }),
        ]),
];

const BOROS_RECKONER: &[Scenario] =
    &[
        Scenario::new("Boros Reckoner deals Phytotitan's combat damage back to its source")
            .interaction(&[names::PHYTOTITAN])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::PHYTOTITAN])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::BOROS_RECKONER])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, names::BOROS_RECKONER),
                Action::choose(P0, DecisionKind::Blocker, names::PHYTOTITAN),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 13,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::PHYTOTITAN,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::PHYTOTITAN,
                    count: 1,
                }),
            ]),
    ];

const BLOOD_CRYPT: &[Scenario] =
    &[
        Scenario::new("Burning Earth punishes nonbasic lands tapped for Putrefy")
            .interaction(&[
                names::BURNING_EARTH,
                names::DARKSTEEL_CITADEL,
                names::OVERGROWN_TOMB,
                names::PUTREFY,
                names::SILVERCOAT_LION,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::BURNING_EARTH, names::SILVERCOAT_LION])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[
                    names::DARKSTEEL_CITADEL,
                    names::BLOOD_CRYPT,
                    names::OVERGROWN_TOMB,
                ],
            )
            .hand(P1, &[names::PUTREFY])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P1, names::PUTREFY),
                Action::choose(P1, DecisionKind::Target, names::SILVERCOAT_LION),
                Action::choose(P0, DecisionKind::TriggerOrder, names::BURNING_EARTH),
                Action::choose(P0, DecisionKind::TriggerOrder, names::BURNING_EARTH),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::PUTREFY),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SILVERCOAT_LION),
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

const WILLOW_GEIST: &[Scenario] = &[
    Scenario::new("Willow Geist gets one counter when Morbid Plunder returns two cards together")
        .interaction(&[names::MORBID_PLUNDER])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::WILLOW_GEIST,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::MORBID_PLUNDER])
        .graveyard(P0, &[names::GRIZZLY_BEARS, names::GRIZZLY_BEARS])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::MORBID_PLUNDER),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::GRIZZLY_BEARS),
                count: 2,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::WILLOW_GEIST,
                kind: CounterKind::PlusOne,
                count: 1,
            }),
        ]),
    Scenario::new("Willow Geist ignores cards Bojuka Bog exiles from the opponent's graveyard")
        .interaction(&[names::BOJUKA_BOG])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::WILLOW_GEIST])
        .hand(P0, &[names::BOJUKA_BOG])
        .library(P0, &[names::ISLAND; 20])
        .graveyard(P1, &[names::GRIZZLY_BEARS, names::GRIZZLY_BEARS])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::PlayLand {
                player: P0,
                card: names::BOJUKA_BOG,
            },
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: None,
                count: 2,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::WILLOW_GEIST,
                kind: CounterKind::PlusOne,
                count: 0,
            }),
        ]),
];

const CLOUDSHIFT: &[Scenario] = &[Scenario::new(
    "Otherworldly Journey does not return a creature Cloudshift already brought back",
)
.interaction(&[names::OTHERWORLDLY_JOURNEY, names::SILVERCOAT_LION])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(P0, &[names::PLAINS, names::PLAINS, names::SILVERCOAT_LION])
.hand(P0, &[names::OTHERWORLDLY_JOURNEY, names::CLOUDSHIFT])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::cast(P0, names::OTHERWORLDLY_JOURNEY),
    Action::AdvanceTo {
        turn: 3,
        step: TurnStep::PrecombatMain,
    },
    Action::cast(P0, names::CLOUDSHIFT),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 3,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::OTHERWORLDLY_JOURNEY),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::CLOUDSHIFT),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::SILVERCOAT_LION,
        count: 1,
    }),
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::SILVERCOAT_LION,
        token: false,
        power: 2,
        toughness: 2,
    }),
])];

const DOCTOR_DOOM_KING_OF_LATVERIA: &[Scenario] =
    &[
        Scenario::new("Doctor Doom drains when Raven's Crime discards a land")
            .interaction(&[names::RAVENS_CRIME])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SWAMP])
            .hand(P0, &[names::RAVENS_CRIME])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::DOCTOR_DOOM_KING_OF_LATVERIA])
            .hand(P1, &[names::FOREST])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::RAVENS_CRIME),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::RAVENS_CRIME),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::DOCTOR_DOOM_KING_OF_LATVERIA,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
    ];

const FAITHLESS_LOOTING: &[Scenario] =
    &[
        Scenario::new("Sneaky Snacker returns on the third card drawn in a turn")
            .interaction(&[
                names::REACH_THROUGH_MISTS,
                names::SNEAKY_SNACKER,
                names::VOLCANIC_ISLAND,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::VOLCANIC_ISLAND, names::VOLCANIC_ISLAND])
            .hand(P0, &[names::REACH_THROUGH_MISTS, names::FAITHLESS_LOOTING])
            .graveyard(P0, &[names::SNEAKY_SNACKER])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::REACH_THROUGH_MISTS),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::cast(P0, names::FAITHLESS_LOOTING),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::SNEAKY_SNACKER,
                    count: 1,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ASHENMOOR_LIEGE, ASHENMOOR_LIEGE),
    (names::CLOUD_COVER, CLOUD_COVER),
    (names::BATTLE_MAMMOTH, BATTLE_MAMMOTH),
    (names::ANGELIC_CUB, ANGELIC_CUB),
    (names::NOBLE_STAND, NOBLE_STAND),
    (names::BLOODBOND_MARCH, BLOODBOND_MARCH),
    (names::BOROS_RECKONER, BOROS_RECKONER),
    (names::BLOOD_CRYPT, BLOOD_CRYPT),
    (names::WILLOW_GEIST, WILLOW_GEIST),
    (names::CLOUDSHIFT, CLOUDSHIFT),
    (
        names::DOCTOR_DOOM_KING_OF_LATVERIA,
        DOCTOR_DOOM_KING_OF_LATVERIA,
    ),
    (names::FAITHLESS_LOOTING, FAITHLESS_LOOTING),
];
