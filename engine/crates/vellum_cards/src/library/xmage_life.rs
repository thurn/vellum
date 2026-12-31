//! Interactions translated from `XMage`'s ability tests, second part.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Pick, Scenario};

const NATURES_WILL: &[Scenario] =
    &[
        Scenario::new("Nature's Will taps the damaged player's lands and untaps yours")
            .interaction(&[names::SUNTAIL_HAWK])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .seats(3)
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::GRIZZLY_BEARS,
                    names::SUNTAIL_HAWK,
                ],
            )
            .hand(P0, &[names::NATURES_WILL])
            .battlefield(
                P1,
                &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
            )
            .battlefield(
                P2,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::NATURES_WILL),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Action::choose(P0, DecisionKind::Attacker, names::SUNTAIL_HAWK),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                Action::choose(P0, DecisionKind::TriggerOrder, names::NATURES_WILL),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::FOREST,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::FOREST,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P2,
                    card: names::FOREST,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::MOUNTAIN,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::MOUNTAIN,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P2,
                    card: names::MOUNTAIN,
                    count: 4,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::ISLAND,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::ISLAND,
                    count: 4,
                }),
                Action::assert(Assertion::Tapped {
                    player: P2,
                    card: names::ISLAND,
                    count: 0,
                }),
            ]),
    ];

const NECROMANCY: &[Scenario] = &[
    Scenario::new("the creature is sacrificed when Disenchant destroys Necromancy")
        .interaction(&[names::DISENCHANT, names::CRAW_WURM])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::NECROMANCY, names::DISENCHANT])
        .graveyard(P0, &[names::CRAW_WURM])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, names::NECROMANCY),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, names::DISENCHANT),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::DISENCHANT),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::NECROMANCY,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::CRAW_WURM,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::NECROMANCY),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::CRAW_WURM),
                count: 1,
            }),
        ]),
    Scenario::new("Yarok doubles Necromancy's enters trigger")
        .interaction(&[
            names::YAROK_THE_DESECRATED,
            names::CRAW_WURM,
            names::SILVERCOAT_LION,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::YAROK_THE_DESECRATED,
            ],
        )
        .hand(P0, &[names::NECROMANCY])
        .graveyard(P0, &[names::CRAW_WURM, names::SILVERCOAT_LION])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, names::NECROMANCY),
            Action::choose(P0, DecisionKind::Target, names::CRAW_WURM),
            Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::NECROMANCY,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::CRAW_WURM,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::SILVERCOAT_LION,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::CRAW_WURM),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SILVERCOAT_LION),
                count: 0,
            }),
        ]),
];

const OATH_OF_KAYA: &[Scenario] =
    &[
        Scenario::new("Oath of Kaya damages a player who attacks your planeswalker")
            .interaction(&[names::LILIANA_DREADHORDE_GENERAL])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::GRIZZLY_BEARS, names::GRIZZLY_BEARS])
            .battlefield(
                P1,
                &[names::OATH_OF_KAYA, names::LILIANA_DREADHORDE_GENERAL],
            )
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
                Action::choose(
                    P0,
                    DecisionKind::AttackTarget,
                    names::LILIANA_DREADHORDE_GENERAL,
                ),
                Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
                Action::choose(
                    P0,
                    DecisionKind::AttackTarget,
                    names::LILIANA_DREADHORDE_GENERAL,
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: names::LILIANA_DREADHORDE_GENERAL,
                    kind: CounterKind::Loyalty,
                    count: 2,
                }),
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

const RIELLE_THE_EVERWISE: &[Scenario] =
    &[
        Scenario::new("Rielle draws for the first cards discarded to Faithless Looting")
            .interaction(&[names::FAITHLESS_LOOTING, names::BRAINWASH])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::MOUNTAIN, names::RIELLE_THE_EVERWISE])
            .hand(
                P0,
                &[
                    names::FAITHLESS_LOOTING,
                    names::BRAINWASH,
                    names::BRAINWASH,
                    names::BRAINWASH,
                ],
            )
            .library(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .library(
                P1,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::FAITHLESS_LOOTING),
                Action::choose(P0, DecisionKind::ChooseObject, names::BRAINWASH),
                Action::choose(P0, DecisionKind::ChooseObject, names::BRAINWASH),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 5,
                }),
            ]),
    ];

const SAKASHIMA_THE_IMPOSTOR: &[Scenario] =
    &[
        Scenario::new("Sakashima enters as a copy of Spellstutter Sprite")
            .interaction(&[names::SPELLSTUTTER_SPRITE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SPELLSTUTTER_SPRITE])
            .battlefield(
                P1,
                &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
            )
            .hand(
                P1,
                &[
                    names::SAKASHIMA_THE_IMPOSTOR,
                    names::SAKASHIMA_THE_IMPOSTOR,
                    names::SAKASHIMA_THE_IMPOSTOR,
                    names::SAKASHIMA_THE_IMPOSTOR,
                ],
            )
            .library(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .library(
                P1,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P1, names::SAKASHIMA_THE_IMPOSTOR),
                Action::choose(P1, DecisionKind::ChooseUpTo, names::SPELLSTUTTER_SPRITE),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 4,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SPELLSTUTTER_SPRITE,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::SAKASHIMA_THE_IMPOSTOR,
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
            ]),
    ];

const SOUL_CONDUIT: &[Scenario] =
    &[
        Scenario::new("Soul Conduit exchanges life totals after Live Fast")
            .interaction(&[names::LIVE_FAST])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SOUL_CONDUIT,
                ],
            )
            .hand(P0, &[names::LIVE_FAST])
            .library(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .library(
                P1,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::LIVE_FAST),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, names::SOUL_CONDUIT, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::LIVE_FAST),
                    count: 1,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P0,
                    kind: CounterKind::Energy,
                    count: 2,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P1,
                    kind: CounterKind::Energy,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::SOUL_CONDUIT,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
            ]),
    ];

const SEARING_BLOOD: &[Scenario] =
    &[
        Scenario::new("Soulfire Grand Master gives Searing Blood lifelink")
            .interaction(&[names::SOULFIRE_GRAND_MASTER, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::SOULFIRE_GRAND_MASTER,
                ],
            )
            .hand(P0, &[names::SEARING_BLOOD])
            .battlefield(P1, &[names::SILVERCOAT_LION])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::SEARING_BLOOD),
                Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SOULFIRE_GRAND_MASTER,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SEARING_BLOOD),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::SILVERCOAT_LION),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 25,
                }),
            ]),
    ];

const DEFLECTING_PALM: &[Scenario] =
    &[
        Scenario::new("Soulfire Grand Master gives the damage of Deflecting Palm lifelink")
            .interaction(&[names::SOULFIRE_GRAND_MASTER, names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[names::MOUNTAIN, names::PLAINS, names::SOULFIRE_GRAND_MASTER],
            )
            .hand(P0, &[names::DEFLECTING_PALM])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[names::LIGHTNING_BOLT])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::cast(P1, names::LIGHTNING_BOLT),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::cast(P0, names::DEFLECTING_PALM),
                Action::choose(P0, DecisionKind::ChooseObject, names::LIGHTNING_BOLT),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::DEFLECTING_PALM),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::NATURES_WILL, NATURES_WILL),
    (names::NECROMANCY, NECROMANCY),
    (names::OATH_OF_KAYA, OATH_OF_KAYA),
    (names::RIELLE_THE_EVERWISE, RIELLE_THE_EVERWISE),
    (names::SAKASHIMA_THE_IMPOSTOR, SAKASHIMA_THE_IMPOSTOR),
    (names::SOUL_CONDUIT, SOUL_CONDUIT),
    (names::SEARING_BLOOD, SEARING_BLOOD),
    (names::DEFLECTING_PALM, DEFLECTING_PALM),
];
