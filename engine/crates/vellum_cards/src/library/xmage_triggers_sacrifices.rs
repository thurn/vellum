//! Interactions translated from `XMage`'s trigger tests: sacrifices and death replacements.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const SU_CHI: &[Scenario] = &[
    Scenario::new("Sage of Lat-Nam sacrificing Su-Chi adds mana that casts Anvilwrought Raptor")
        .interaction(&[names::ANVILWROUGHT_RAPTOR, names::SAGE_OF_LAT_NAM])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::SU_CHI, names::SAGE_OF_LAT_NAM])
        .hand(P0, &[names::ANVILWROUGHT_RAPTOR])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P0, names::SAGE_OF_LAT_NAM, 0),
            Action::cast(P0, names::ANVILWROUGHT_RAPTOR),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::ANVILWROUGHT_RAPTOR,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SU_CHI),
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::SAGE_OF_LAT_NAM,
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: names::SAGE_OF_LAT_NAM,
                count: 0,
            }),
        ]),
    Scenario::new("Su-Chi blinked by Ephemerate and then sacrificed adds mana once")
        .interaction(&[
            names::ANVILWROUGHT_RAPTOR,
            names::EPHEMERATE,
            names::SAGE_OF_LAT_NAM,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::SU_CHI, names::SAGE_OF_LAT_NAM, names::PLAINS])
        .hand(P0, &[names::EPHEMERATE, names::ANVILWROUGHT_RAPTOR])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::cast(P0, names::EPHEMERATE),
            Action::choose(P0, DecisionKind::Target, names::SU_CHI),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P0, names::SAGE_OF_LAT_NAM, 0),
            Action::cast(P0, names::ANVILWROUGHT_RAPTOR),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::ANVILWROUGHT_RAPTOR,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SU_CHI),
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::SAGE_OF_LAT_NAM,
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: names::SAGE_OF_LAT_NAM,
                count: 0,
            }),
        ]),
    Scenario::new("sacrificing Su-Chi in response to Flame Slash still adds mana")
        .interaction(&[
            names::ANVILWROUGHT_RAPTOR,
            names::FLAME_SLASH,
            names::SAGE_OF_LAT_NAM,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::SAGE_OF_LAT_NAM,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(
            P0,
            &[
                names::SU_CHI,
                names::FLAME_SLASH,
                names::ANVILWROUGHT_RAPTOR,
            ],
        )
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::SU_CHI),
            Action::cast(P0, names::FLAME_SLASH),
            Action::choose(P0, DecisionKind::Target, names::SU_CHI),
            Action::activate(P0, names::SAGE_OF_LAT_NAM, 0),
            Action::cast(P0, names::ANVILWROUGHT_RAPTOR),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::ANVILWROUGHT_RAPTOR,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SU_CHI),
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::SAGE_OF_LAT_NAM,
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: names::SAGE_OF_LAT_NAM,
                count: 0,
            }),
        ]),
];

const PHYREXIAN_VAULT: &[Scenario] =
    &[
        Scenario::new(
            "Savra gains life when sacrificing a black and green creature effect applies",
        )
        .interaction(&[names::SAVRA_QUEEN_OF_THE_GOLGARI])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::SAVRA_QUEEN_OF_THE_GOLGARI,
                names::PHYREXIAN_VAULT,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::GRIZZLY_BEARS,
            ],
        )
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P0, names::PHYREXIAN_VAULT, 0),
            Action::choose(P0, DecisionKind::ChooseObject, names::GRIZZLY_BEARS),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 22,
            }),
        ]),
    ];

const LIGHTNING_BOLT: &[Scenario] = &[
    Scenario::new("Showstopper's granted death trigger deals damage when the creature dies")
        .interaction(&[names::SHOWSTOPPER, names::SILVERCOAT_LION])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::SWAMP,
                names::SILVERCOAT_LION,
            ],
        )
        .hand(P0, &[names::SHOWSTOPPER, names::LIGHTNING_BOLT])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::ORNITHOPTER])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::SHOWSTOPPER),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::cast(P0, names::LIGHTNING_BOLT),
            Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::AdvanceTo {
                turn: 1,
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
                zone: Zone::Graveyard,
                card: Some(names::SHOWSTOPPER),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SILVERCOAT_LION),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::ORNITHOPTER),
                count: 1,
            }),
        ]),
    Scenario::new("Stone Haven Outfitter draws when its equipped creature dies")
        .interaction(&[
            names::SILVERCOAT_LION,
            names::STONE_HAVEN_OUTFITTER,
            names::SWIFTFOOT_BOOTS,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::STONE_HAVEN_OUTFITTER,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::SWIFTFOOT_BOOTS,
                names::SILVERCOAT_LION,
            ],
        )
        .hand(P0, &[names::LIGHTNING_BOLT])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P0, names::SWIFTFOOT_BOOTS, 1),
            Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::cast(P0, names::LIGHTNING_BOLT),
            Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::LIGHTNING_BOLT),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SILVERCOAT_LION),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
        ]),
];

const STONE_HAVEN_OUTFITTER: &[Scenario] =
    &[
        Scenario::new("Stone Haven Outfitter pumps an equipped creature")
            .interaction(&[names::SILVERCOAT_LION, names::SWIFTFOOT_BOOTS])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::STONE_HAVEN_OUTFITTER,
                    names::MOUNTAIN,
                    names::SWIFTFOOT_BOOTS,
                    names::SILVERCOAT_LION,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, names::SWIFTFOOT_BOOTS, 1),
                Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::SILVERCOAT_LION,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
    ];

const SHOCK: &[Scenario] =
    &[
        Scenario::new("Supernatural Stamina returns Channeler Initiate with its enters counters")
            .interaction(&[names::CHANNELER_INITIATE, names::SUPERNATURAL_STAMINA])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(
                P0,
                &[
                    names::CHANNELER_INITIATE,
                    names::SUPERNATURAL_STAMINA,
                    names::SHOCK,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::CHANNELER_INITIATE),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::SUPERNATURAL_STAMINA),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::cast(P0, names::SHOCK),
                Action::choose(P0, DecisionKind::Target, names::CHANNELER_INITIATE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SUPERNATURAL_STAMINA),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SHOCK),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::CHANNELER_INITIATE,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::CHANNELER_INITIATE,
                    token: false,
                    power: 0,
                    toughness: 1,
                }),
            ]),
    ];

const TIDEHOLLOW_SCULLER: &[Scenario] =
    &[
        Scenario::new("Tidehollow Sculler's exiled card returns when Lightning Bolt kills it")
            .interaction(&[names::BLOODFLOW_CONNOISSEUR, names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::ISLAND,
                    names::ISLAND,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[names::TIDEHOLLOW_SCULLER, names::LIGHTNING_BOLT])
            .library(P0, &[names::ISLAND; 20])
            .hand(P1, &[names::BLOODFLOW_CONNOISSEUR])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::BLOODFLOW_CONNOISSEUR),
                    count: 1,
                }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::TIDEHOLLOW_SCULLER),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::BLOODFLOW_CONNOISSEUR),
                    count: 0,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::TIDEHOLLOW_SCULLER,
                    count: 1,
                }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::choose(P0, DecisionKind::Target, names::TIDEHOLLOW_SCULLER),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::TIDEHOLLOW_SCULLER,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::BLOODFLOW_CONNOISSEUR),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::BLOODFLOW_CONNOISSEUR),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::TIDEHOLLOW_SCULLER,
                    count: 0,
                }),
            ]),
    ];

const VENGEFUL_TOWNSFOLK: &[Scenario] = &[Scenario::new(
    "a death replaced for Vengeful Townsfolk triggers only for creatures that died",
)
.interaction(&[
    names::ABANDONED_SARCOPHAGUS,
    names::ANGEL_OF_THE_GOD_PHARAOH,
    names::BABA_LYSAGA_NIGHT_WITCH,
])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(
    P0,
    &[
        names::VENGEFUL_TOWNSFOLK,
        names::BABA_LYSAGA_NIGHT_WITCH,
        names::ANGEL_OF_THE_GOD_PHARAOH,
        names::ABANDONED_SARCOPHAGUS,
    ],
)
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::activate(P0, names::BABA_LYSAGA_NIGHT_WITCH, 0),
    Action::choose(
        P0,
        DecisionKind::ChooseUpTo,
        names::ANGEL_OF_THE_GOD_PHARAOH,
    ),
    Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::End,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Exile,
        card: Some(names::ANGEL_OF_THE_GOD_PHARAOH),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::VENGEFUL_TOWNSFOLK,
        count: 1,
    }),
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::VENGEFUL_TOWNSFOLK,
        token: false,
        power: 3,
        toughness: 3,
    }),
])];

const SYNOD_CENTURION: &[Scenario] = &[Scenario::new(
    "Synod Centurion is sacrificed once its controller controls no other artifact",
)
.interaction(&[names::DEMONS_HORN, names::SHATTER])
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
        names::MOUNTAIN,
        names::DEMONS_HORN,
    ],
)
.hand(P0, &[names::SHATTER, names::SYNOD_CENTURION])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::cast(P0, names::SYNOD_CENTURION),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::cast(P0, names::SHATTER),
    Action::choose(P0, DecisionKind::Target, names::DEMONS_HORN),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::End,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::DEMONS_HORN),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::SHATTER),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::SYNOD_CENTURION),
        count: 1,
    }),
])];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SU_CHI, SU_CHI),
    (names::PHYREXIAN_VAULT, PHYREXIAN_VAULT),
    (names::LIGHTNING_BOLT, LIGHTNING_BOLT),
    (names::STONE_HAVEN_OUTFITTER, STONE_HAVEN_OUTFITTER),
    (names::SHOCK, SHOCK),
    (names::TIDEHOLLOW_SCULLER, TIDEHOLLOW_SCULLER),
    (names::VENGEFUL_TOWNSFOLK, VENGEFUL_TOWNSFOLK),
    (names::SYNOD_CENTURION, SYNOD_CENTURION),
];
