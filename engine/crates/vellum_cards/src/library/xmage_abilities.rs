//! Interactions translated from XMage's ability tests.

use crate::names;
use vellum_card::{Castings, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const DANITHA_NEW_BENALIAS_LIGHT: &[Scenario] =
    &[
        Scenario::new("Danitha lets one Equipment a turn be cast from the graveyard")
            .interaction(&[
                names::WASTES,
                names::RAFF_CAPASHEN_SHIPS_MAGE,
                names::BONESPLITTER,
                names::KITESAIL,
                names::FIELD_CREEPER,
                names::TRUSTY_MACHETE,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::DANITHA_NEW_BENALIAS_LIGHT,
                    names::WASTES,
                    names::WASTES,
                    names::WASTES,
                    names::RAFF_CAPASHEN_SHIPS_MAGE,
                ],
            )
            .graveyard(
                P0,
                &[names::BONESPLITTER, names::KITESAIL, names::FIELD_CREEPER],
            )
            .graveyard(P1, &[names::TRUSTY_MACHETE])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: names::BONESPLITTER,
                    available: true,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: names::KITESAIL,
                    available: true,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: names::TRUSTY_MACHETE,
                    available: false,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: names::FIELD_CREEPER,
                    available: false,
                }),
                Action::cast(P0, names::KITESAIL),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::KITESAIL,
                    count: 1,
                }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: names::BONESPLITTER,
                    available: false,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: names::BONESPLITTER,
                    available: true,
                }),
                Action::cast(P0, names::BONESPLITTER),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::BONESPLITTER,
                    count: 1,
                }),
            ]),
    ];

const KARADOR_GHOST_CHIEFTAIN: &[Scenario] =
    &[
        Scenario::new("Karador casts the creature of an adventurer card from the graveyard")
            .interaction(&[names::LONESOME_UNICORN, names::RIDER_IN_NEED])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::KARADOR_GHOST_CHIEFTAIN,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .graveyard(P0, &[names::LONESOME_UNICORN])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: names::LONESOME_UNICORN,
                    available: true,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: names::RIDER_IN_NEED,
                    available: false,
                }),
                Action::cast(P0, names::LONESOME_UNICORN),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::LONESOME_UNICORN,
                    count: 1,
                }),
            ]),
    ];

const DEVASTATION_TIDE: &[Scenario] =
    &[
        Scenario::new("Devastation Tide returns a planeswalker with the other nonland permanents")
            .interaction(&[
                names::SILVERCOAT_LION,
                names::VAMPIRIC_RITES,
                names::HEDRON_ARCHIVE,
                names::KARN_LIBERATED,
                names::NIMBUS_MAZE,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::SILVERCOAT_LION,
                    names::VAMPIRIC_RITES,
                    names::HEDRON_ARCHIVE,
                    names::KARN_LIBERATED,
                    names::NIMBUS_MAZE,
                ],
            )
            .hand(P0, &[names::DEVASTATION_TIDE])
            .battlefield(
                P1,
                &[
                    names::SILVERCOAT_LION,
                    names::VAMPIRIC_RITES,
                    names::HEDRON_ARCHIVE,
                    names::KARN_LIBERATED,
                    names::NIMBUS_MAZE,
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::DEVASTATION_TIDE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::SILVERCOAT_LION),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::VAMPIRIC_RITES),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::HEDRON_ARCHIVE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::KARN_LIBERATED),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::NIMBUS_MAZE),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::SILVERCOAT_LION),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::VAMPIRIC_RITES),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::HEDRON_ARCHIVE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::KARN_LIBERATED),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::NIMBUS_MAZE),
                    count: 0,
                }),
            ]),
    ];

const TIME_STOP: &[Scenario] = &[
    Scenario::new("Time Stop exiles a split card spell on the stack")
        .interaction(&[names::SILVERCOAT_LION, names::FIRE_ICE])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::SILVERCOAT_LION,
            ],
        )
        .hand(P0, &[names::TIME_STOP])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::FIRE_ICE])
        .actions(&[
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::Cast {
                player: P1,
                card: names::FIRE_ICE,
                face: FaceIx::BACK,
                costs: Castings::NONE,
            },
            Action::choose(P1, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::cast(P0, names::TIME_STOP),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: Some(names::FIRE_ICE),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(names::TIME_STOP),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(names::FIRE_ICE),
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::SILVERCOAT_LION,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: None,
                count: 0,
            }),
        ]),
];

const SUNDIAL_OF_THE_INFINITE: &[Scenario] =
    &[
        Scenario::new("Sundial of the Infinite ends the turn and exiles a removal spell")
            .interaction(&[names::DISENCHANT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
            .hand(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::SUNDIAL_OF_THE_INFINITE,
                ],
            )
            .battlefield(P1, &[names::PLAINS, names::PLAINS])
            .hand(P1, &[names::DISENCHANT])
            .actions(&[
                Action::cast(P0, names::SUNDIAL_OF_THE_INFINITE),
                Action::pass(P0),
                Action::cast(P1, names::DISENCHANT),
                Action::activate(P0, names::SUNDIAL_OF_THE_INFINITE, 0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::DISENCHANT),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SUNDIAL_OF_THE_INFINITE,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 7,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];

const FEATHER_THE_REDEEMED: &[Scenario] =
    &[
        Scenario::new("Feather exiles Lightning Bolt and returns it at the end step")
            .interaction(&[names::GRIZZLY_BEARS, names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::FEATHER_THE_REDEEMED,
                    names::MOUNTAIN,
                    names::GRIZZLY_BEARS,
                    names::GRIZZLY_BEARS,
                ],
            )
            .hand(P0, &[names::LIGHTNING_BOLT])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::choose(P0, DecisionKind::Target, names::GRIZZLY_BEARS),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::GRIZZLY_BEARS,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 0,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 1,
                }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PostcombatMain,
                },
            ]),
    ];

const DRAGON_WHELP: &[Scenario] =
    &[
        Scenario::new("a reanimated Dragon Whelp counts its activations as a new object")
            .interaction(&[names::REANIMATE, names::UNNATURAL_SPEED, names::TERROR])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::SWAMP,
                    names::DRAGON_WHELP,
                ],
            )
            .hand(P0, &[names::REANIMATE, names::UNNATURAL_SPEED])
            .battlefield(P1, &[names::SWAMP, names::SWAMP])
            .hand(P1, &[names::TERROR])
            .actions(&[
                Action::activate(P0, names::DRAGON_WHELP, 0),
                Action::pass(P0),
                Action::cast(P1, names::TERROR),
                Action::pass(P0),
                Action::cast(P0, names::REANIMATE),
                Action::pass(P0),
                Action::cast(P0, names::UNNATURAL_SPEED),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::DRAGON_WHELP),
                Action::activate(P0, names::DRAGON_WHELP, 0),
                Action::activate(P0, names::DRAGON_WHELP, 0),
                Action::activate(P0, names::DRAGON_WHELP, 0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::UNNATURAL_SPEED),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::REANIMATE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::TERROR),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::DRAGON_WHELP,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::DRAGON_WHELP,
                    token: false,
                    power: 2,
                    toughness: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::DRAGON_WHELP),
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 16,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 15,
                }),
            ]),
    ];

const MACHINATE: &[Scenario] =
    &[
        Scenario::new("Machinate looks at one card for each artifact you control")
            .interaction(&[names::SEAT_OF_THE_SYNOD])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::SEAT_OF_THE_SYNOD,
                    names::SEAT_OF_THE_SYNOD,
                    names::SEAT_OF_THE_SYNOD,
                    names::SEAT_OF_THE_SYNOD,
                ],
            )
            .hand(P0, &[names::MACHINATE])
            .battlefield(P1, &[names::SEAT_OF_THE_SYNOD, names::SEAT_OF_THE_SYNOD])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::MACHINATE),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (
        names::DANITHA_NEW_BENALIAS_LIGHT,
        DANITHA_NEW_BENALIAS_LIGHT,
    ),
    (names::KARADOR_GHOST_CHIEFTAIN, KARADOR_GHOST_CHIEFTAIN),
    (names::DEVASTATION_TIDE, DEVASTATION_TIDE),
    (names::TIME_STOP, TIME_STOP),
    (names::SUNDIAL_OF_THE_INFINITE, SUNDIAL_OF_THE_INFINITE),
    (names::FEATHER_THE_REDEEMED, FEATHER_THE_REDEEMED),
    (names::DRAGON_WHELP, DRAGON_WHELP),
    (names::MACHINATE, MACHINATE),
];
